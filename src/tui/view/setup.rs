//! The folder chooser.

use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Style, Stylize},
    text::Line,
    widgets::{Cell, Paragraph, Row},
};

use super::{hint_bar, table};
use crate::tui::{mascot, setup::Setup};

const COUNT_WIDTH: u16 = 9;

pub fn render_setup(frame: &mut Frame, setup: &mut Setup, elapsed: Duration) {
    let [header, location, list, chosen, hints] = Layout::vertical([
        Constraint::Length(mascot::HEIGHT),
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(2),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let area = frame.area();
    frame
        .buffer_mut()
        .set_style(area, Style::new().fg(setup.theme.text));

    mascot::render(
        frame,
        header,
        "Woof! Where do you keep your projects?",
        "Mark the folders and I'll track down the repositories.",
        false,
        elapsed,
        &setup.theme,
    );
    let theme = setup.theme;
    let keys = [
        ("space/click", "mark"),
        ("→", "open"),
        ("←", "back"),
        ("enter", "save"),
        ("esc", "cancel"),
    ];
    frame.render_widget(hint_bar(&keys, &theme), hints);

    let current = setup
        .current()
        .map_or("Drives".to_string(), |dir| dir.display().to_string());
    let lines = vec![
        Line::default(),
        Line::from(vec!["  browsing: ".fg(theme.muted), current.into()]),
        Line::from(vec![
            "  filter:   ".fg(theme.muted),
            match setup.filter() {
                "" => "type to narrow the list".fg(theme.muted),
                filter => filter.to_string().into(),
            },
        ]),
    ];
    frame.render_widget(Paragraph::new(lines), location);

    let rows: Vec<Row> = setup
        .visible()
        .map(|folder| {
            let mark = if setup.marked().contains(&folder.path) {
                "[x]"
            } else {
                "[ ]"
            };
            let count = match folder.repositories {
                0 => String::new(),
                1 => "1 repo".to_string(),
                n => format!("{n} repos"),
            };
            Row::new([
                Cell::from(mark),
                Cell::from(folder.name.clone()),
                Cell::from(Line::from(count).right_aligned()).fg(theme.muted),
            ])
        })
        .collect();
    let widths = [
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(COUNT_WIDTH),
    ];
    setup.rows = list;
    frame.render_stateful_widget(table(rows, widths, &theme), list, &mut setup.table);

    let summary = if setup.marked().is_empty() {
        Line::from("  Nothing marked yet. Mark one or more, then press enter.").fg(theme.muted)
    } else {
        let folders: Vec<String> = setup
            .marked()
            .iter()
            .map(|dir| dir.display().to_string())
            .collect();
        Line::from(format!(
            "  will search ({}): {}",
            folders.len(),
            folders.join(", ")
        ))
    };
    frame.render_widget(Paragraph::new(vec![Line::default(), summary]), chosen);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::view::testing::{LATER, screen};

    #[test]
    fn narrow_terminals_wrap_what_the_mascot_says() {
        let mut setup = Setup::new(None, Vec::new());
        let screen = screen(45, 20, |frame| render_setup(frame, &mut setup, LATER));
        assert!(screen.contains("projects?"));
        assert!(screen.contains("repositories."));
    }

    #[test]
    fn setup_shows_folders_and_what_is_marked() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("projects/api/.git")).unwrap();
        let mut setup = Setup::new(Some(tmp.path().into()), Vec::new());

        let screen = screen(70, 20, |frame| render_setup(frame, &mut setup, LATER));

        assert!(screen.contains("> [ ]  projects"));
        assert!(screen.contains("1 repo"));
        assert!(screen.contains("Nothing marked yet"));
        assert!(screen.contains("esc cancel"));
    }
}
