//! Turns terminal events into the keys the screens understand.

use std::{
    io,
    time::{Duration, Instant},
};

use ratatui::crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};

/// How often the screen is refreshed while waiting for input.
const TICK: Duration = Duration::from_millis(50);
/// Terminals send several scroll events for a single notch of the wheel.
const SCROLL_PAUSE: Duration = Duration::from_millis(40);

#[derive(Debug, PartialEq)]
pub enum Pressed {
    Key(KeyEvent),
    /// Left click on a terminal row.
    Click(u16),
}

#[derive(Default)]
pub struct Input {
    scrolled: Option<Instant>,
}

impl Input {
    /// Waits up to one tick for a key or a click. The wheel counts as the arrows.
    pub fn next(&mut self) -> io::Result<Option<Pressed>> {
        if !event::poll(TICK)? {
            return Ok(None);
        }
        Ok(self.translate(event::read()?, Instant::now()))
    }

    fn translate(&mut self, event: Event, now: Instant) -> Option<Pressed> {
        let code = match event {
            Event::Key(key) => {
                return (key.kind != KeyEventKind::Release).then_some(Pressed::Key(key));
            }
            Event::Mouse(mouse) => match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => return Some(Pressed::Click(mouse.row)),
                MouseEventKind::ScrollUp => KeyCode::Up,
                MouseEventKind::ScrollDown => KeyCode::Down,
                _ => return None,
            },
            _ => return None,
        };
        if self
            .scrolled
            .is_some_and(|last| now.duration_since(last) < SCROLL_PAUSE)
        {
            return None;
        }
        self.scrolled = Some(now);
        Some(Pressed::Key(KeyEvent::new(code, KeyModifiers::NONE)))
    }
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::MouseEvent;

    use super::*;

    fn scroll() -> Event {
        Event::Mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        })
    }

    #[test]
    fn one_notch_of_the_wheel_moves_one_row() {
        let mut input = Input::default();
        let start = Instant::now();
        let down = Some(KeyCode::Down);
        let code = |pressed| match pressed {
            Some(Pressed::Key(key)) => Some(key.code),
            _ => None,
        };
        assert_eq!(code(input.translate(scroll(), start)), down);
        let burst = start + Duration::from_millis(5);
        assert_eq!(code(input.translate(scroll(), burst)), None);
        let next = start + SCROLL_PAUSE;
        assert_eq!(code(input.translate(scroll(), next)), down);
    }
}
