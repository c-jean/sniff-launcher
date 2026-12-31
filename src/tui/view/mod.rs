//! Drawing, one module per screen. No state changes here.

mod picker;
mod setup;

pub use picker::{PICKER_HEIGHT, render_picker};
pub use setup::render_setup;

use ratatui::{
    layout::Constraint,
    style::Stylize,
    text::{Line, Span},
    widgets::{Row, Table},
};

use super::Theme;

/// The keys and what they do, on one line.
fn hint_bar(keys: &[(&str, &str)], theme: &Theme) -> Line<'static> {
    let mut spans = vec![Span::raw("  ")];
    for &(key, what) in keys {
        spans.push(key.to_string().fg(theme.accent).bold());
        spans.push(format!(" {what}   ").fg(theme.muted));
    }
    Line::from(spans)
}

/// A list with a marker on the selected row.
fn table<'a, const N: usize>(
    rows: Vec<Row<'a>>,
    widths: [Constraint; N],
    theme: &Theme,
) -> Table<'a> {
    Table::new(rows, widths)
        .column_spacing(2)
        .highlight_symbol(Span::from("> ").fg(theme.accent).bold())
        .row_highlight_style(theme.selected)
}

#[cfg(test)]
mod testing {
    use std::time::Duration;

    use ratatui::{Frame, Terminal, backend::TestBackend};

    /// Long enough for the mascot to finish talking.
    pub const LATER: Duration = Duration::from_secs(5);

    /// What a terminal of that size would show.
    pub fn screen(width: u16, height: u16, render: impl FnOnce(&mut Frame)) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(render).unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content
            .chunks(usize::from(width))
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        println!("{screen}");
        screen
    }
}
