//! The repository list, inline or full screen.

use std::{
    path::Path,
    time::{Duration, SystemTime},
};

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Cell, Row},
};

use super::{hint_bar, table};
use crate::{
    config::ListLayout,
    repository::Repository,
    tui::{
        Theme,
        app::{App, Hit},
        mascot,
    },
};

/// Ten repositories, plus the search, column titles, details, hints and a blank.
pub const PICKER_HEIGHT: u16 = 15;
const ACTIVITY_WIDTH: u16 = 13;

/// Shorter full screen terminals leave the mascot out, to make room for the list.
const MIN_HEIGHT_FOR_MASCOT: u16 = 18;

pub fn render_picker(frame: &mut Frame, app: &mut App, layout: ListLayout, elapsed: Duration) {
    let mut area = frame.area();
    // Everything without a color of its own is main text.
    frame
        .buffer_mut()
        .set_style(area, Style::new().fg(app.theme.text));
    if layout == ListLayout::Fullscreen && area.height >= MIN_HEIGHT_FOR_MASCOT {
        let [header, _, rest] = Layout::vertical([
            Constraint::Length(mascot::HEIGHT),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        mascot::render(
            frame,
            header,
            &greeting(app),
            "Tip: `sniff <name>` jumps straight to a repository.",
            app.is_scanning(),
            elapsed,
            &app.theme,
        );
        area = rest;
    }
    render_search_and_list(frame, area, app);
}

fn greeting(app: &App) -> String {
    match (app.is_scanning(), app.total()) {
        (true, _) => "Sniff sniff… following the scent.".to_string(),
        (false, 0) => "Woof. I lost the scent: no repositories here.".to_string(),
        (false, 1) => "Woof! I found 1 repository.".to_string(),
        (false, total) => format!("Woof! I found {total} repositories."),
    }
}

fn render_search_and_list(frame: &mut Frame, area: Rect, app: &mut App) {
    let [search, list, _, details, hints] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);

    render_search(frame, search, app);
    let theme = app.theme;
    let hint_line = key_hints(app);
    frame.render_widget(hint_line, hints);

    if app.len() == 0 {
        let message = match (app.is_scanning(), app.total()) {
            (true, 0) => "",
            (false, 0) => "  No repositories found. Choose folders with `sniff setup`.",
            _ => "  No repository or branch matches. Press esc to clear the search.",
        };
        frame.render_widget(Line::from(message).fg(theme.warning), list);
        return;
    }

    let home = dirs::home_dir();
    let now = SystemTime::now();
    let widest = |text: fn(&Repository) -> &str| {
        app.matches()
            .map(|(r, _)| Line::from(text(r)).width())
            .max()
            .unwrap_or(0)
    };
    let folder_of = |repository: &Repository| {
        let parent = repository.path.parent().unwrap_or(&repository.path);
        short_path(parent, home.as_deref())
    };
    let folder = app
        .matches()
        .map(|(r, _)| Line::from(folder_of(r)).width())
        .max()
        .unwrap_or(0);
    // What is left after the marker, the date and the gaps between columns.
    let available = usize::from(list.width).saturating_sub(2 + usize::from(ACTIVITY_WIDTH) + 6);
    let (name_width, branch_width, folder_width) = columns(
        available,
        widest(|r| &r.name).max(10),
        widest(|r| r.branch.as_deref().unwrap_or("")).max(6),
        folder,
    );
    let widths = [
        Constraint::Length(name_width as u16),
        Constraint::Length(branch_width as u16),
        Constraint::Min(0),
        Constraint::Length(ACTIVITY_WIDTH),
    ];

    let header = Row::new([
        Cell::from("name"),
        Cell::from("branch"),
        Cell::from("folder"),
        Cell::from(Line::from("last activity").right_aligned()),
    ])
    .fg(theme.muted);
    let rows: Vec<Row> = app
        .matches()
        .map(|(repository, hit)| {
            let (name_hit, branch_hit): (&[u32], &[u32]) = match hit {
                Hit::Name(positions) => (positions, &[]),
                Hit::Branch(positions) => (&[], positions),
            };
            let name = ellipsize(&repository.name, name_width);
            let name = highlight(&name, name_hit, &theme);
            let branch = repository.branch.as_deref().unwrap_or("");
            let branch = highlight(&ellipsize(branch, branch_width), branch_hit, &theme);
            let folder = ellipsize_start(&folder_of(repository), folder_width);
            Row::new([
                Cell::from(name),
                Cell::from(branch),
                Cell::from(folder).fg(theme.muted),
                Cell::from(activity(repository, now)).fg(theme.muted),
            ])
        })
        .collect();
    // The first line of the list holds the column titles.
    app.rows = Rect {
        y: list.y + 1,
        height: list.height.saturating_sub(1),
        ..list
    };
    let repositories = table(rows, widths, &theme).header(header);
    frame.render_stateful_widget(repositories, list, &mut app.table);

    if let Some(repository) = app.selected() {
        frame.render_widget(describe(repository).fg(theme.muted), details);
    }
}

fn render_search(frame: &mut Frame, area: Rect, app: &App) {
    let state = if app.is_scanning() {
        "searching… "
    } else {
        ""
    };
    let total = app.total();
    let count = match (app.query().is_empty(), total) {
        (true, 1) => "1 repository".to_string(),
        (true, _) => format!("{total} repositories"),
        (false, _) => format!("{} of {total} match", app.len()),
    };
    let counter = format!("{state}{count}  ");
    let [query, count] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(Line::from(counter.as_str()).width() as u16),
    ])
    .areas(area);
    let muted = app.theme.muted;
    let mut line = vec![
        "  search: ".fg(muted),
        app.query().to_string().into(),
        "_".fg(app.theme.accent),
    ];
    if app.query().is_empty() {
        line.push("  type a name or a branch".fg(muted));
    }
    frame.render_widget(Line::from(line), query);
    frame.render_widget(Line::from(counter).fg(muted), count);
}

/// How long ago Git last recorded a commit, checkout or pull.
fn activity(repository: &Repository, now: SystemTime) -> Line<'static> {
    let text = repository
        .last_activity
        .map(|time| age(now.duration_since(time).unwrap_or_default()))
        .unwrap_or_default();
    Line::from(text).right_aligned()
}

/// What else there is to know about the selected repository.
fn describe(repository: &Repository) -> Line<'static> {
    let mut spans = vec![Span::raw("  ")];
    if let Some(main) = &repository.worktree_of {
        spans.push(format!("worktree of {main} · ").into());
    }
    let action = repository.last_action.as_deref();
    let action = action.map_or("no commits yet".to_string(), |a| {
        format!("last git action: {a}")
    });
    spans.push(action.into());
    Line::from(spans)
}

fn key_hints(app: &App) -> Line<'static> {
    let esc = if app.query().is_empty() {
        "quit"
    } else {
        "clear"
    };
    let keys = [
        ("↑↓", "move"),
        ("enter", "open in editor"),
        ("tab", "go to folder"),
        ("esc", esc),
    ];
    hint_bar(&keys, &app.theme)
}

/// Underlines the characters that matched the query.
fn highlight(name: &str, positions: &[u32], theme: &Theme) -> Line<'static> {
    let spans: Vec<Span> = name
        .chars()
        .zip(0u32..)
        .map(|(c, position)| {
            let span = Span::raw(c.to_string());
            if positions.contains(&position) {
                span.fg(theme.secondary).add_modifier(Modifier::UNDERLINED)
            } else {
                span
            }
        })
        .collect();
    Line::from(spans)
}

/// Writes the home folder as `~`.
fn short_path(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| path.strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()),
        None => path.display().to_string(),
    }
}

/// Widths of the name, branch and folder columns within `available` characters.
/// The folder keeps a minimum, and name and branch share the rest fairly.
fn columns(available: usize, name: usize, branch: usize, folder: usize) -> (usize, usize, usize) {
    const FOLDER_MIN: usize = 18;
    let rest = available.saturating_sub(folder.min(FOLDER_MIN));
    let (name, branch) = if name + branch <= rest {
        (name, branch)
    } else if name <= rest / 2 {
        (name, rest - name)
    } else if branch <= rest / 2 {
        (rest - branch, branch)
    } else {
        (rest - rest / 2, rest / 2)
    };
    (name, branch, available.saturating_sub(name + branch))
}

/// Keeps the end of `text`, which for a folder is what tells it apart.
fn ellipsize_start(text: &str, width: usize) -> String {
    let length = text.chars().count();
    if length <= width {
        return text.to_string();
    }
    let skipped = length - width.saturating_sub(1);
    format!("…{}", text.chars().skip(skipped).collect::<String>())
}

/// Shortens `text` to `width` characters, marking that something is missing.
fn ellipsize(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    let kept: String = text.chars().take(width.saturating_sub(1)).collect();
    format!("{kept}…")
}

/// Time since the last activity, in the largest unit that fits.
fn age(elapsed: Duration) -> String {
    const DAY: u64 = 24 * 60 * 60;
    let days = elapsed.as_secs() / DAY;
    match days {
        0 => "today".to_string(),
        1..30 => format!("{days}d ago"),
        30..365 => format!("{}mo ago", days / 30),
        _ => format!("{}y ago", days / 365),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        history::History,
        tui::{
            app::tests::repository,
            view::testing::{LATER, screen},
        },
    };

    fn picker(names: &[&str], query: &str) -> String {
        let mut app = App::new(History::default(), query.to_string());
        app.extend(names.iter().map(|name| repository(name)).collect());
        app.finish_scan();
        screen(70, PICKER_HEIGHT, |frame| {
            render_picker(frame, &mut app, ListLayout::Inline, LATER)
        })
    }

    #[test]
    fn shows_search_list_and_hints() {
        let screen = picker(&["api", "web"], "");
        assert!(screen.contains("search: _"));
        assert!(screen.contains("2 repositories"));
        assert!(screen.contains("name        branch"));
        assert!(screen.contains("last activity"));
        assert!(screen.contains("> api"));
        assert!(screen.contains("esc quit"));
    }

    #[test]
    fn full_screen_adds_the_mascot_when_there_is_room() {
        let mut app = App::new(History::default(), String::new());
        app.extend(vec![repository("api")]);
        app.finish_scan();
        let mut draw = |height| {
            screen(70, height, |frame| {
                render_picker(frame, &mut app, ListLayout::Fullscreen, LATER)
            })
        };
        let tall = draw(20);
        assert!(tall.contains("▼"));
        assert!(tall.contains("I found 1 repository."));
        assert!(tall.contains("> api"));
        assert!(!draw(12).contains("▼"));
    }

    #[test]
    fn shows_branch_and_details_of_the_selected_repository() {
        let mut app = App::new(History::default(), String::new());
        app.extend(vec![Repository {
            branch: Some("feature/login".to_string()),
            last_action: Some("commit: add login".to_string()),
            worktree_of: Some("erp".to_string()),
            last_activity: Some(SystemTime::now()),
            ..repository("erp-wt1")
        }]);
        app.finish_scan();
        let screen = screen(80, PICKER_HEIGHT, |frame| {
            render_picker(frame, &mut app, ListLayout::Inline, LATER)
        });
        assert!(screen.contains("feature/login"));
        assert!(screen.contains("worktree of erp · last git action: commit: add login"));
        assert!(screen.contains("today"));
    }

    #[test]
    fn long_names_leave_room_for_the_folder() {
        let mut app = App::new(History::default(), String::new());
        app.extend(vec![Repository {
            path: "/srv/clients/WebApplication1/better-price-scraper".into(),
            branch: Some("feature/CERP-2929-ajuste-de-facturas".to_string()),
            ..repository("better-price-scraper")
        }]);
        app.finish_scan();
        let screen = screen(80, PICKER_HEIGHT, |frame| {
            render_picker(frame, &mut app, ListLayout::Inline, LATER)
        });
        assert!(screen.contains("WebApplication1"));
        assert!(screen.contains('…'));
    }

    #[test]
    fn shares_the_columns() {
        assert_eq!(columns(80, 10, 6, 30), (10, 6, 64));
        assert_eq!(columns(60, 30, 40, 30), (21, 21, 18));
        assert_eq!(columns(60, 10, 40, 30), (10, 32, 18));
        assert_eq!(ellipsize_start("/srv/clients/app", 8), "…nts/app");
    }

    #[test]
    fn explains_an_empty_list() {
        assert!(picker(&[], "").contains("No repositories found"));
        assert!(picker(&["api"], "zzz").contains("No repository or branch matches"));
    }

    #[test]
    fn shortens_the_home_folder() {
        let home = Path::new("/home/ann");
        let separator = std::path::MAIN_SEPARATOR;
        assert_eq!(short_path(home, Some(home)), "~");
        assert_eq!(
            short_path(&home.join("code"), Some(home)),
            format!("~{separator}code")
        );
        assert_eq!(short_path(Path::new("/srv"), Some(home)), "/srv");
    }

    #[test]
    fn formats_age() {
        let days = |n: u64| Duration::from_secs(n * 24 * 60 * 60);
        assert_eq!(age(days(0)), "today");
        assert_eq!(age(days(3)), "3d ago");
        assert_eq!(age(days(65)), "2mo ago");
        assert_eq!(age(days(800)), "2y ago");
    }
}
