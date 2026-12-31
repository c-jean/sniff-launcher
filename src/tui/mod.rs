//! Interactive screens. The picker is drawn inline, below the prompt, and the
//! folder setup takes the whole screen. Both draw on stderr.

mod app;
mod input;
mod mascot;
mod screen;
mod setup;
mod theme;
mod view;

pub use theme::Theme;

use std::{
    io::{self, IsTerminal},
    ops::ControlFlow,
    path::PathBuf,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::Instant,
};

use anyhow::{Result, ensure};
use ratatui::{
    Terminal, TerminalOptions, Viewport, backend::CrosstermBackend, crossterm::terminal,
};

use self::{
    app::{Action, App},
    input::{Input, Pressed},
    mascot::Timer,
    screen::Screen,
    setup::Setup,
};
use crate::{
    config::{Config, ListLayout},
    history::History,
    repository::Repository,
    scanner,
};

type Stderr = Terminal<CrosstermBackend<io::Stderr>>;

/// What to do with the chosen repository.
#[derive(Debug, PartialEq)]
pub enum Choice {
    /// Go there and open the editor.
    Open(Repository),
    /// Only go there.
    Cd(Repository),
}

/// Scans `roots` while showing the list. Returns `None` if the user cancels.
pub fn pick(config: &Config, history: History, query: String) -> Result<Option<Choice>> {
    ensure_interactive()?;

    let (roots, layout, animation) = (config.roots.clone(), config.layout, config.animation);
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        scanner::scan(&roots, |repository| match sender.send(repository) {
            Ok(()) => ControlFlow::Continue(()),
            // The picker is gone, so there is no point in going on.
            Err(_) => ControlFlow::Break(()),
        });
    });

    let mut app = App::new(history, query);
    app.theme = Theme::new(config.theme);
    if layout == ListLayout::Fullscreen {
        let _screen = Screen::full()?;
        let mut terminal = Terminal::new(CrosstermBackend::new(io::stderr()))?;
        return run(&mut terminal, &receiver, app, layout, animation);
    }

    let _screen = Screen::raw()?;
    let (_, height) = terminal::size()?;
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(io::stderr()),
        TerminalOptions {
            viewport: Viewport::Inline(view::PICKER_HEIGHT.min(height)),
        },
    )?;
    let choice = run(&mut terminal, &receiver, app, layout, animation);

    // Removes the list, leaving the cursor where it started.
    let origin = terminal.get_frame().area().as_position();
    terminal.clear()?;
    terminal.set_cursor_position(origin)?;
    choice
}

fn run(
    terminal: &mut Stderr,
    receiver: &Receiver<Repository>,
    mut app: App,
    layout: ListLayout,
    animation: bool,
) -> Result<Option<Choice>> {
    let mut timer = Timer::new(animation);
    let mut input = Input::default();
    loop {
        if app.is_scanning() {
            receive(&mut app, receiver);
        }
        let elapsed = timer.elapsed(app.is_scanning(), Instant::now());
        terminal.draw(|frame| view::render_picker(frame, &mut app, layout, elapsed))?;

        let action = match input.next()? {
            Some(Pressed::Key(key)) => app.on_key(key),
            Some(Pressed::Click(row)) => app.on_click(row),
            None => Action::Continue,
        };
        match action {
            Action::Continue => {}
            Action::Choose(choice) => return Ok(Some(choice)),
            Action::Quit => return Ok(None),
        }
    }
}

/// Moves everything the scanner has found so far into the app.
fn receive(app: &mut App, receiver: &Receiver<Repository>) {
    let mut batch = Vec::new();
    let finished = loop {
        match receiver.try_recv() {
            Ok(repository) => batch.push(repository),
            Err(TryRecvError::Empty) => break false,
            Err(TryRecvError::Disconnected) => break true,
        }
    };
    app.extend(batch);
    if finished {
        app.finish_scan();
    }
}

/// Lets the user mark folders to search, starting from the configured ones.
/// Returns `None` if the user cancels.
pub fn setup(config: &Config) -> Result<Option<Vec<PathBuf>>> {
    ensure_interactive()?;
    let _screen = Screen::full()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stderr()))?;
    let mut setup = Setup::new(dirs::home_dir(), config.roots.clone());
    setup.theme = Theme::new(config.theme);
    let mut timer = Timer::new(config.animation);
    let mut input = Input::default();
    loop {
        let elapsed = timer.elapsed(false, Instant::now());
        terminal.draw(|frame| view::render_setup(frame, &mut setup, elapsed))?;
        let action = match input.next()? {
            Some(Pressed::Key(key)) => setup.on_key(key),
            Some(Pressed::Click(row)) => {
                setup.on_click(row);
                setup::Action::Continue
            }
            None => setup::Action::Continue,
        };
        match action {
            setup::Action::Continue => {}
            setup::Action::Save(folders) => return Ok(Some(folders)),
            setup::Action::Quit => return Ok(None),
        }
    }
}

fn ensure_interactive() -> Result<()> {
    ensure!(
        io::stdin().is_terminal() && io::stderr().is_terminal(),
        "this needs an interactive terminal, use `sniff add <folder>` to add folders"
    );
    Ok(())
}
