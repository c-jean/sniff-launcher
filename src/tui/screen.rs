//! Puts the terminal in the mode a screen needs and restores it afterwards.

use std::io;

use ratatui::crossterm::{
    cursor,
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

/// Restores the terminal on drop, including on errors and panics.
pub struct Screen {
    alternate: bool,
}

impl Screen {
    pub fn raw() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        Ok(Self { alternate: false })
    }

    pub fn full() -> io::Result<Self> {
        let mut screen = Self::raw()?;
        execute!(io::stderr(), EnterAlternateScreen, cursor::Hide)?;
        screen.alternate = true;
        // For the wheel. Inline, the mouse is left to scroll the terminal.
        execute!(io::stderr(), EnableMouseCapture)?;
        Ok(screen)
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        // Nothing useful can be done if restoring fails.
        if self.alternate {
            let _ = execute!(io::stderr(), DisableMouseCapture, LeaveAlternateScreen);
        }
        let _ = execute!(io::stderr(), cursor::Show);
        let _ = terminal::disable_raw_mode();
    }
}
