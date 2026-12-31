//! State of the folder chooser: browse folders and mark the ones to search.

use std::path::{Path, PathBuf};

use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::Rect,
    widgets::TableState,
};

use super::Theme;
use crate::folders::{self, Folder};

#[derive(Debug, PartialEq)]
pub enum Action {
    Continue,
    Save(Vec<PathBuf>),
    Quit,
}

pub struct Setup {
    /// Folder being browsed. `None` shows the drives.
    current: Option<PathBuf>,
    folders: Vec<Folder>,
    filter: String,
    marked: Vec<PathBuf>,
    /// Selected row (within the visible folders) and scroll offset.
    pub table: TableState,
    /// Where the rows were last drawn, to know which one is clicked.
    pub rows: Rect,
    pub theme: Theme,
}

impl Setup {
    pub fn new(start: Option<PathBuf>, marked: Vec<PathBuf>) -> Self {
        let mut setup = Self {
            current: None,
            folders: Vec::new(),
            filter: String::new(),
            marked,
            table: TableState::default(),
            rows: Rect::default(),
            theme: Theme::default(),
        };
        setup.open(start);
        setup
    }

    pub fn current(&self) -> Option<&PathBuf> {
        self.current.as_ref()
    }

    pub fn filter(&self) -> &str {
        &self.filter
    }

    pub fn marked(&self) -> &[PathBuf] {
        &self.marked
    }

    pub fn is_marked(&self, folder: &Folder) -> bool {
        self.position(&folder.path).is_some()
    }

    fn position(&self, path: &Path) -> Option<usize> {
        let wanted = folders::identity(path);
        self.marked
            .iter()
            .position(|marked| folders::identity(marked) == wanted)
    }

    pub fn visible(&self) -> impl Iterator<Item = &Folder> {
        let filter = self.filter.to_lowercase();
        self.folders
            .iter()
            .filter(move |folder| folder.name.to_lowercase().contains(&filter))
    }

    fn selected(&self) -> Option<&Folder> {
        self.visible().nth(self.table.selected()?)
    }

    pub fn on_key(&mut self, key: KeyEvent) -> Action {
        // AltGr arrives as Ctrl+Alt on Windows, so only Ctrl without Alt counts.
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL)
            && !key.modifiers.contains(KeyModifiers::ALT);
        let row = self.table.selected().unwrap_or(0);
        match key.code {
            KeyCode::Esc if !self.filter.is_empty() => {
                self.filter.clear();
                self.select(0);
            }
            KeyCode::Esc => return Action::Quit,
            KeyCode::Char('c') if ctrl => return Action::Quit,
            KeyCode::Enter if !self.marked.is_empty() => {
                return Action::Save(self.marked.clone());
            }
            KeyCode::Up => self.select(row.saturating_sub(1)),
            KeyCode::Down => self.select(row + 1),
            KeyCode::Right => {
                if let Some(path) = self.selected().map(|f| f.path.clone()) {
                    self.open(Some(path));
                }
            }
            KeyCode::Left => self.go_up(),
            KeyCode::Char(' ') => self.toggle(),
            KeyCode::Backspace => {
                self.filter.pop();
                self.select(0);
            }
            KeyCode::Char(c) if !ctrl => {
                self.filter.push(c);
                self.select(0);
            }
            _ => {}
        }
        Action::Continue
    }

    /// Clicking a folder marks or unmarks it.
    pub fn on_click(&mut self, y: u16) {
        if y < self.rows.y || y >= self.rows.bottom() {
            return;
        }
        let row = self.table.offset() + usize::from(y - self.rows.y);
        if row < self.visible().count() {
            self.select(row);
            self.toggle();
        }
    }

    fn open(&mut self, dir: Option<PathBuf>) {
        self.folders = folders::list(dir.as_deref());
        self.current = dir;
        self.filter.clear();
        self.table = TableState::default().with_selected(0);
    }

    /// Goes to the parent folder, leaving the cursor on the one just left.
    fn go_up(&mut self) {
        let Some(left) = self.current.clone() else {
            return;
        };
        self.open(left.parent().map(PathBuf::from));
        let row = self.visible().position(|folder| folder.path == left);
        self.select(row.unwrap_or(0));
    }

    fn toggle(&mut self) {
        let Some(path) = self.selected().map(|f| f.path.clone()) else {
            return;
        };
        match self.position(&path) {
            Some(index) => {
                self.marked.remove(index);
            }
            None => self.marked.push(path),
        }
    }

    fn select(&mut self, row: usize) {
        let last = self.visible().count().saturating_sub(1);
        self.table.select(Some(row.min(last)));
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn press(setup: &mut Setup, code: KeyCode) -> Action {
        setup.on_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn tree() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        for dir in ["music", "projects/client", "work"] {
            fs::create_dir_all(tmp.path().join(dir)).unwrap();
        }
        tmp
    }

    fn setup(root: &Path) -> Setup {
        Setup::new(Some(root.into()), Vec::new())
    }

    #[test]
    fn marks_several_folders_and_saves_them() {
        let tmp = tree();
        let mut setup = setup(tmp.path());
        press(&mut setup, KeyCode::Down);
        press(&mut setup, KeyCode::Char(' '));
        press(&mut setup, KeyCode::Down);
        press(&mut setup, KeyCode::Char(' '));
        let expected = vec![tmp.path().join("projects"), tmp.path().join("work")];
        assert_eq!(press(&mut setup, KeyCode::Enter), Action::Save(expected));
    }

    #[test]
    fn enter_needs_at_least_one_marked_folder() {
        let tmp = tree();
        let mut setup = setup(tmp.path());
        press(&mut setup, KeyCode::Char(' '));
        press(&mut setup, KeyCode::Char(' '));
        assert_eq!(press(&mut setup, KeyCode::Enter), Action::Continue);
    }

    #[test]
    fn esc_clears_the_filter_before_cancelling() {
        let tmp = tree();
        let mut setup = setup(tmp.path());
        press(&mut setup, KeyCode::Char('w'));
        assert_eq!(press(&mut setup, KeyCode::Esc), Action::Continue);
        assert_eq!(press(&mut setup, KeyCode::Esc), Action::Quit);
    }

    #[test]
    fn click_marks_a_folder() {
        let tmp = tree();
        let mut setup = setup(tmp.path());
        setup.rows = Rect::new(0, 8, 40, 5);
        setup.on_click(9);
        setup.on_click(12);
        assert_eq!(setup.marked(), [tmp.path().join("projects")]);
    }

    #[test]
    fn browses_into_folders_and_back() {
        let tmp = tree();
        let mut setup = setup(tmp.path());
        press(&mut setup, KeyCode::Char('p'));
        press(&mut setup, KeyCode::Right);
        assert_eq!(setup.selected().unwrap().name, "client");
        press(&mut setup, KeyCode::Left);
        assert_eq!(setup.selected().unwrap().name, "projects");
    }
}
