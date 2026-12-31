//! State of the picker and how keys change it. No drawing here.

use std::cmp::Reverse;

use nucleo_matcher::{
    Config, Matcher, Utf32Str,
    pattern::{CaseMatching, Normalization, Pattern},
};
use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::Rect,
    widgets::TableState,
};

use super::{Choice, Theme};
use crate::{history::History, repository::Repository};

/// Rows moved by Page Up and Page Down.
const PAGE: usize = 10;

#[derive(Debug, PartialEq)]
pub enum Action {
    Continue,
    Choose(Choice),
    Quit,
}

/// A repository that passes the filter.
struct Match {
    index: usize,
    hit: Hit,
}

/// Where the query matched, with the positions of the matching characters.
#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    Name(Vec<u32>),
    Branch(Vec<u32>),
}

pub struct App {
    repositories: Vec<Repository>,
    /// In display order.
    matches: Vec<Match>,
    query: String,
    /// Selected row (within `matches`) and scroll offset.
    pub table: TableState,
    /// Where the rows were last drawn, to know which one is clicked.
    pub rows: Rect,
    pub theme: Theme,
    scanning: bool,
    history: History,
    matcher: Matcher,
}

impl App {
    pub fn new(history: History, query: String) -> Self {
        Self {
            repositories: Vec::new(),
            matches: Vec::new(),
            query,
            table: TableState::default().with_selected(0),
            rows: Rect::default(),
            theme: Theme::default(),
            scanning: true,
            history,
            matcher: Matcher::new(Config::DEFAULT),
        }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn total(&self) -> usize {
        self.repositories.len()
    }

    pub fn len(&self) -> usize {
        self.matches.len()
    }

    /// Visible repositories and where each one matched.
    pub fn matches(&self) -> impl Iterator<Item = (&Repository, &Hit)> {
        self.matches
            .iter()
            .map(|m| (&self.repositories[m.index], &m.hit))
    }

    pub fn selected(&self) -> Option<&Repository> {
        let found = self.matches.get(self.table.selected()?)?;
        self.repositories.get(found.index)
    }

    pub fn is_scanning(&self) -> bool {
        self.scanning
    }

    pub fn finish_scan(&mut self) {
        self.scanning = false;
    }

    /// Adds repositories, keeping the list sorted and the same one selected.
    pub fn extend(&mut self, found: Vec<Repository>) {
        if found.is_empty() {
            return;
        }
        // Before the user moves, the cursor stays at the top.
        let selected = match self.table.selected() {
            Some(0) | None => None,
            Some(_) => self.selected().map(|r| r.path.clone()),
        };
        // Opening a repository from sniff counts as activity too.
        let history = &self.history;
        self.repositories.extend(found.into_iter().map(|mut r| {
            r.last_activity = r.last_activity.max(history.last_opened(&r.path));
            r
        }));
        // Most recent first, then by name.
        self.repositories.sort_by_cached_key(|r| {
            (
                Reverse(r.last_activity),
                r.name.to_lowercase(),
                r.path.clone(),
            )
        });
        self.filter();
        let row = selected.and_then(|path| self.matches().position(|(r, _)| r.path == path));
        self.table.select(Some(row.unwrap_or(0)));
    }

    pub fn on_key(&mut self, key: KeyEvent) -> Action {
        // AltGr arrives as Ctrl+Alt on Windows, so only Ctrl without Alt counts.
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL)
            && !key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            // Clears the search first, so a typo does not close the list.
            KeyCode::Esc if !self.query.is_empty() => {
                self.query.clear();
                self.search();
            }
            KeyCode::Esc => return Action::Quit,
            KeyCode::Char('c') if ctrl => return Action::Quit,
            KeyCode::Enter => {
                if let Some(repository) = self.selected() {
                    return Action::Choose(Choice::Open(repository.clone()));
                }
            }
            KeyCode::Tab => {
                if let Some(repository) = self.selected() {
                    return Action::Choose(Choice::Cd(repository.clone()));
                }
            }
            // The same keys as fzf, for those who do not leave the home row.
            KeyCode::Char('p' | 'k') if ctrl => self.select(self.row().saturating_sub(1)),
            KeyCode::Char('n' | 'j') if ctrl => self.select(self.row() + 1),
            KeyCode::Char('u') if ctrl => {
                self.query.clear();
                self.search();
            }
            KeyCode::Up => self.select(self.row().saturating_sub(1)),
            KeyCode::Down => self.select(self.row() + 1),
            KeyCode::PageUp => self.select(self.row().saturating_sub(PAGE)),
            KeyCode::PageDown => self.select(self.row() + PAGE),
            KeyCode::Home => self.select(0),
            KeyCode::End => self.select(usize::MAX),
            KeyCode::Backspace => {
                self.query.pop();
                self.search();
            }
            KeyCode::Char(c) if !ctrl => {
                self.query.push(c);
                self.search();
            }
            _ => {}
        }
        Action::Continue
    }

    /// Clicking a repository is selecting it and pressing Enter.
    pub fn on_click(&mut self, y: u16) -> Action {
        if y < self.rows.y || y >= self.rows.bottom() {
            return Action::Continue;
        }
        let row = self.table.offset() + usize::from(y - self.rows.y);
        if row >= self.matches.len() {
            return Action::Continue;
        }
        self.select(row);
        self.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
    }

    fn row(&self) -> usize {
        self.table.selected().unwrap_or(0)
    }

    fn select(&mut self, row: usize) {
        let last = self.matches.len().saturating_sub(1);
        self.table.select(Some(row.min(last)));
    }

    /// Applies a new query, going back to the best match.
    fn search(&mut self) {
        self.filter();
        self.table = TableState::default().with_selected(0);
    }

    fn filter(&mut self) {
        let pattern = Pattern::parse(&self.query, CaseMatching::Ignore, Normalization::Smart);
        let mut buffer = Vec::new();
        let mut scored: Vec<((bool, u32), Match)> = self
            .repositories
            .iter()
            .enumerate()
            .filter_map(|(index, repository)| {
                let mut find = |text: &str| {
                    let text = Utf32Str::new(text, &mut buffer);
                    let mut positions = Vec::new();
                    let score = pattern.indices(text, &mut self.matcher, &mut positions)?;
                    Some((score, positions))
                };
                let (rank, hit) = match find(&repository.name) {
                    Some((score, positions)) => ((true, score), Hit::Name(positions)),
                    None => {
                        let (score, positions) = find(repository.branch.as_deref()?)?;
                        ((false, score), Hit::Branch(positions))
                    }
                };
                Some((rank, Match { index, hit }))
            })
            .collect();
        // Names before branches. Stable: equal scores keep the most recent first.
        scored.sort_by_key(|&(rank, _)| Reverse(rank));
        self.matches = scored.into_iter().map(|(_, found)| found).collect();
    }
}

#[cfg(test)]
pub mod tests {
    use std::{path::Path, time::SystemTime};

    use super::*;

    pub fn repository(name: &str) -> Repository {
        Repository {
            name: name.to_string(),
            path: format!("/code/{name}").into(),
            ..Default::default()
        }
    }

    fn app_with(history: History) -> App {
        let mut app = App::new(history, String::new());
        app.extend(["web", "api", "sniff-launcher"].map(repository).to_vec());
        app
    }

    fn app() -> App {
        app_with(History::default())
    }

    fn press(app: &mut App, code: KeyCode) -> Action {
        app.on_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn names(app: &App) -> Vec<&str> {
        app.matches().map(|(r, _)| r.name.as_str()).collect()
    }

    #[test]
    fn filters_while_typing() {
        let mut app = app();
        for c in "SNLA".chars() {
            press(&mut app, KeyCode::Char(c));
        }
        assert_eq!(names(&app), ["sniff-launcher"]);
        let chosen = Choice::Open(repository("sniff-launcher"));
        assert_eq!(press(&mut app, KeyCode::Enter), Action::Choose(chosen));
        for _ in 0..4 {
            press(&mut app, KeyCode::Backspace);
        }
        assert_eq!(names(&app), ["api", "sniff-launcher", "web"]);
    }

    #[test]
    fn finds_by_branch_after_names() {
        let mut app = App::new(History::default(), "login".to_string());
        let on_branch = Repository {
            branch: Some("feature/login".to_string()),
            ..repository("api")
        };
        app.extend(vec![on_branch, repository("login-page")]);
        assert_eq!(names(&app), ["login-page", "api"]);
    }

    #[test]
    fn esc_clears_the_search_before_quitting() {
        let mut app = app();
        press(&mut app, KeyCode::Char('w'));
        assert_eq!(press(&mut app, KeyCode::Esc), Action::Continue);
        assert_eq!(app.query(), "");
        assert_eq!(press(&mut app, KeyCode::Esc), Action::Quit);
    }

    #[test]
    fn starts_with_the_query_from_the_command_line() {
        let mut app = App::new(History::default(), "we".to_string());
        app.extend(["web", "api"].map(repository).to_vec());
        assert_eq!(names(&app), ["web"]);
    }

    #[test]
    fn recently_opened_repositories_come_first() {
        let mut history = History::default();
        history.record(Path::new("/code/web"), SystemTime::now());
        assert_eq!(names(&app_with(history)), ["web", "api", "sniff-launcher"]);
    }

    #[test]
    fn git_activity_orders_the_list() {
        let active = Repository {
            last_activity: Some(SystemTime::now()),
            ..repository("web")
        };
        let mut app = App::new(History::default(), String::new());
        app.extend(vec![repository("api"), active]);
        assert_eq!(names(&app), ["web", "api"]);
    }

    #[test]
    fn ctrl_keys_move_and_clear() {
        let mut app = app();
        let ctrl = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
        app.on_key(ctrl('n'));
        assert_eq!(app.selected().unwrap().name, "sniff-launcher");
        app.on_key(ctrl('k'));
        assert_eq!(app.selected().unwrap().name, "api");
        press(&mut app, KeyCode::Char('w'));
        app.on_key(ctrl('u'));
        assert_eq!(app.query(), "");
    }

    #[test]
    fn click_opens_the_repository_under_the_pointer() {
        let mut app = app();
        app.rows = Rect::new(0, 3, 40, 10);
        assert_eq!(app.on_click(1), Action::Continue);
        assert_eq!(app.on_click(8), Action::Continue);
        let chosen = Choice::Open(repository("web"));
        assert_eq!(app.on_click(5), Action::Choose(chosen));
    }

    #[test]
    fn tab_only_changes_directory() {
        let mut app = app();
        let chosen = Choice::Cd(repository("api"));
        assert_eq!(press(&mut app, KeyCode::Tab), Action::Choose(chosen));
    }

    #[test]
    fn arrows_stay_inside_the_list() {
        let mut app = app();
        press(&mut app, KeyCode::Up);
        assert_eq!(app.selected().unwrap().name, "api");
        for _ in 0..5 {
            press(&mut app, KeyCode::Down);
        }
        assert_eq!(app.selected().unwrap().name, "web");
        press(&mut app, KeyCode::Home);
        assert_eq!(app.selected().unwrap().name, "api");
    }

    #[test]
    fn new_results_do_not_move_the_cursor_to_another_repository() {
        let mut app = app();
        press(&mut app, KeyCode::Down);
        app.extend(vec![repository("aaa")]);
        assert_eq!(app.selected().unwrap().name, "sniff-launcher");
    }

    #[test]
    fn untouched_cursor_stays_at_the_top() {
        let mut app = app();
        app.extend(vec![repository("aaa")]);
        assert_eq!(app.selected().unwrap().name, "aaa");
    }

    #[test]
    fn enter_without_matches_does_nothing() {
        let mut app = app();
        press(&mut app, KeyCode::Char('x'));
        press(&mut app, KeyCode::Down);
        assert_eq!(press(&mut app, KeyCode::Enter), Action::Continue);
    }

    #[test]
    fn quits_with_esc_or_ctrl_c() {
        let mut app = app();
        assert_eq!(press(&mut app, KeyCode::Esc), Action::Quit);
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(app.on_key(ctrl_c), Action::Quit);
    }
}
