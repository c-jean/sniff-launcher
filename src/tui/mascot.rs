//! The bloodhound that speaks for sniff.
//!
//! As with Astro's Houston, the drawing is tiny and the charm is in the motion:
//! words appear one by one while the mouth moves, and it smiles when done.

use std::time::{Duration, Instant};

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span, Text},
    widgets::{Paragraph, Wrap},
};

use super::Theme;

pub const HEIGHT: u16 = 5;
const WIDTH: u16 = 15;
/// Time between two words.
const WORD: Duration = Duration::from_millis(120);
const MOUTHS: [char; 4] = ['o', '─', '○', '◡'];
/// Narrower speech needs every line for wrapped text.
const ROOMY: u16 = 55;

/// Times what the hound says: it starts over when a search ends and there is
/// something new to tell.
pub struct Timer {
    animation: bool,
    busy: bool,
    since: Instant,
}

impl Timer {
    pub fn new(animation: bool) -> Self {
        Self {
            animation,
            busy: false,
            since: Instant::now(),
        }
    }

    /// Time the current message has been on screen.
    pub fn elapsed(&mut self, busy: bool, now: Instant) -> Duration {
        if busy != self.busy {
            self.busy = busy;
            self.since = now;
        }
        if self.animation {
            now.duration_since(self.since)
        } else {
            // Long enough for everything to have been said.
            Duration::from_secs(60 * 60)
        }
    }
}

/// Draws the hound saying `message`, as it looks `elapsed` after starting.
/// While `busy` it sniffs instead of smiling.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    message: &str,
    note: &str,
    busy: bool,
    elapsed: Duration,
    theme: &Theme,
) {
    let [hound, speech] =
        Layout::horizontal([Constraint::Length(WIDTH), Constraint::Min(0)]).areas(area);

    let step = (elapsed.as_millis() / WORD.as_millis()) as usize;
    let words: Vec<&str> = message.split_whitespace().collect();
    let talking = step + 1 < words.len();
    let said = words[..words.len().min(step + 1)].join(" ");

    let art = Text::from_iter(face(busy, talking, step).map(|line| paint(line, theme)));
    frame.render_widget(Paragraph::new(art), hound);

    let note = if talking { "" } else { note };
    let mut lines = vec![
        Line::from("sniff:".fg(theme.accent).bold()),
        Line::from(said).bold(),
        Line::from(note.to_string()).fg(theme.muted),
    ];
    if speech.width >= ROOMY {
        lines.insert(0, Line::default());
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), speech);
}

/// Colors the nose apart from the rest of the drawing.
fn paint(line: String, theme: &Theme) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    for c in line.chars() {
        let color = match c {
            '▼' | '▽' => theme.secondary,
            '≈' => theme.tertiary,
            _ => theme.accent,
        };
        spans.push(c.to_string().fg(color));
    }
    Line::from(spans)
}

/// A small head with a wrinkled forehead and ears hanging below the chin.
fn face(busy: bool, talking: bool, step: usize) -> [String; HEIGHT as usize] {
    let eye = if busy || talking { '●' } else { '◠' };
    let nose = if busy && step % 2 == 1 { '▽' } else { '▼' };
    let mouth = if talking {
        MOUTHS[step % MOUTHS.len()]
    } else if busy {
        '─'
    } else {
        '◡'
    };
    [
        "  ╭─≈≈≈─╮".to_string(),
        format!(" ╭┤ {eye} {eye} ├╮"),
        format!(" ││  {nose}  ││"),
        format!(" ││╰─{mouth}─╯││"),
        " ╰╯     ╰╯".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smiles_once_it_has_finished_talking() {
        assert!(face(false, true, 0)[1].contains('●'));
        assert!(face(false, true, 0)[3].contains('o'));
        assert!(face(false, false, 9)[1].contains('◠'));
        assert!(face(false, false, 9)[3].contains('◡'));
    }

    #[test]
    fn sniffs_without_smiling_while_busy() {
        assert!(face(true, false, 8)[2].contains('▼'));
        assert!(face(true, false, 9)[2].contains('▽'));
        assert!(!face(true, false, 9)[3].contains('◡'));
    }

    #[test]
    fn starts_talking_again_when_the_search_ends() {
        let mut timer = Timer::new(true);
        let start = Instant::now();
        let second = Duration::from_secs(1);
        timer.elapsed(true, start);
        assert_eq!(timer.elapsed(true, start + second), second);
        assert_eq!(timer.elapsed(false, start + 3 * second), Duration::ZERO);
        assert_eq!(timer.elapsed(false, start + 4 * second), second);
    }

    #[test]
    fn says_everything_at_once_without_animation() {
        let elapsed = Timer::new(false).elapsed(false, Instant::now());
        assert!(elapsed > Duration::from_secs(60));
    }
}
