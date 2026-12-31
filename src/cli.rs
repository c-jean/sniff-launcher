//! Command line interface: argument parsing and what each command does.

use std::{
    env,
    ops::ControlFlow,
    path::{Path, PathBuf},
    time::SystemTime,
};

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand, ValueEnum};

use crate::{
    config::{Config, ListLayout, ThemeName},
    editor,
    history::History,
    repository::Repository,
    scanner,
    shell::{self, Shell},
    tui::{self, Choice, Theme},
};

const EXAMPLES: &str = "Examples:
  sniff                  pick a repository from the list
  sniff api              open `api` straight away, if there is only one match
  sniff add ~/projects   search that folder too
  sniff editor cursor    open repositories with another editor";

/// Sniff out your local Git repositories. Run without a command to pick one.
#[derive(Debug, Parser)]
#[command(
    version,
    name = "sniff",
    bin_name = "sniff",
    args_conflicts_with_subcommands = true,
    after_help = EXAMPLES
)]
pub struct Cli {
    /// Open the repository matching this name, or list the matches
    query: Option<String>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Choose the folders to search, interactively
    Setup,
    /// Search for repositories in one or more folders
    Add {
        #[arg(required = true)]
        folders: Vec<String>,
    },
    /// Stop searching in a folder
    Remove { folder: String },
    /// Set the editor, with its options if any: "code -n"
    Editor { command: String },
    /// Show the list inline or full screen
    Layout { layout: ListLayout },
    /// Turn the mascot's animation on or off
    Animation { state: Switch },
    /// Choose the colors
    Theme { theme: ThemeName },
    /// Show the current configuration
    Config,
    /// Print the shell function that lets sniff change directory
    Init { shell: Shell },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Switch {
    On,
    Off,
}

impl Cli {
    pub fn run(self) -> Result<()> {
        // `init` runs from the shell profile, so it must not depend on the config file.
        if let Some(Command::Init { shell }) = self.command {
            let exe = env::current_exe().context("cannot locate the sniff executable")?;
            print!("{}", shell::init_script(shell, &exe.to_string_lossy()));
            return Ok(());
        }

        let path = Config::path()?;
        let mut config = Config::load(&path)?;
        match self.command {
            None => open(&mut config, &path, self.query.unwrap_or_default()),
            Some(Command::Setup) => {
                setup(&mut config, &path)?;
                Ok(())
            }
            Some(Command::Add { folders }) => {
                // All or nothing, and nothing is announced before it is saved.
                let added = folders
                    .iter()
                    .map(|folder| config.add_root(folder))
                    .collect::<Result<Vec<_>>>()?;
                config.save(&path)?;
                for root in added {
                    println!("Added {}", root.display());
                }
                println!("Run `sniff` to pick a repository.");
                Ok(())
            }
            Some(Command::Remove { folder }) => {
                ensure!(
                    config.remove_root(&folder)?,
                    "that folder is not configured"
                );
                config.save(&path)
            }
            Some(Command::Editor { command }) => {
                editor::resolve(&command)?;
                config.editor = command;
                config.save(&path)
            }
            Some(Command::Layout { layout }) => {
                config.layout = layout;
                config.save(&path)
            }
            Some(Command::Animation { state }) => {
                config.animation = matches!(state, Switch::On);
                config.save(&path)
            }
            Some(Command::Theme { theme }) => {
                config.theme = theme;
                config.save(&path)
            }
            Some(Command::Config) => {
                show(&config, &path);
                Ok(())
            }
            Some(Command::Init { .. }) => unreachable!("handled above"),
        }
    }
}

fn show(config: &Config, path: &Path) {
    println!("File:   {}", path.display());
    println!("Editor: {}", config.editor);
    let layout = match config.layout {
        ListLayout::Inline => "inline",
        ListLayout::Fullscreen => "fullscreen",
    };
    println!("Layout: {layout}");
    let animation = if config.animation { "on" } else { "off" };
    println!("Animation: {animation}");
    if let Some(theme) = config.theme.to_possible_value() {
        println!("Theme: {}", theme.get_name());
    }
    for root in &config.roots {
        let count = find(std::slice::from_ref(root)).len();
        println!("Folder: {} (repositories: {count})", root.display());
    }
}

/// The main workflow: choose a repository, go there and open the editor.
fn open(config: &mut Config, path: &Path, query: String) -> Result<()> {
    // First run: choose the folders, then carry on to the list.
    if config.roots.is_empty() && !setup(config, path)? {
        return Ok(());
    }

    let history_path = History::path(path);
    let mut history = History::load(&history_path);

    let direct = if query.is_empty() {
        None
    } else {
        only_match(find(&config.roots), &query)
    };
    let choice = match direct {
        Some(repository) => Some(Choice::Open(repository)),
        None => tui::pick(config, history.clone(), query)?,
    };
    let Some(choice) = choice else {
        return Ok(());
    };
    let (repository, open_editor) = match choice {
        Choice::Open(repository) => (repository, true),
        Choice::Cd(repository) => (repository, false),
    };

    history.record(&repository.path, SystemTime::now());
    if let Err(error) = history.save(&history_path) {
        eprintln!("sniff: {error:#}");
    }

    // Requested before opening the editor, so the shell moves even if it fails.
    let cd_file = shell::cd_file();
    match &cd_file {
        Some(file) => shell::request_cd(file, &repository.path)?,
        None if !open_editor => println!("{}", repository.path.display()),
        None => {}
    }

    if open_editor {
        editor::open(&config.editor, &repository.path)?;
        let check = Theme::new(config.theme).check();
        eprintln!("{check} {} → opened in {}", repository.name, config.editor);
    } else {
        eprintln!("{} {}", Theme::new(config.theme).check(), repository.name);
    }
    if cd_file.is_none() {
        eprintln!("  To change directory too, set up your shell: see `sniff init --help`.");
    }
    Ok(())
}

fn find(roots: &[PathBuf]) -> Vec<Repository> {
    let mut repositories = Vec::new();
    scanner::scan(roots, |repository| {
        repositories.push(repository);
        ControlFlow::Continue(())
    });
    repositories
}

/// The repository a query points to without doubt: the only one with that exact
/// name or, failing that, the only one containing it.
fn only_match(repositories: Vec<Repository>, query: &str) -> Option<Repository> {
    let query = query.to_lowercase();
    let (mut exact, mut partial): (Vec<_>, Vec<_>) = repositories
        .into_iter()
        .filter(|r| r.name.to_lowercase().contains(&query))
        .partition(|r| r.name.to_lowercase() == query);
    let candidates = if exact.is_empty() {
        &mut partial
    } else {
        &mut exact
    };
    if candidates.len() == 1 {
        candidates.pop()
    } else {
        None
    }
}

/// Lets the user choose the folders to search. Returns `false` if cancelled.
fn setup(config: &mut Config, path: &Path) -> Result<bool> {
    let Some(roots) = tui::setup(config)? else {
        return Ok(false);
    };
    config.roots = roots;
    config.save(path)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matched(query: &str) -> Option<String> {
        let repositories = ["angular", "angular-project", "bag-it"]
            .map(|name| Repository::new(format!("/code/{name}").into()))
            .to_vec();
        only_match(repositories, query).map(|r| r.name)
    }

    #[test]
    fn jumps_only_when_there_is_no_doubt() {
        assert_eq!(matched("BAG").as_deref(), Some("bag-it"));
        assert_eq!(matched("angular").as_deref(), Some("angular"));
        assert_eq!(matched("ang"), None);
        assert_eq!(matched("nothing"), None);
    }

    #[test]
    fn a_word_is_a_query_unless_it_is_a_command() {
        let query = Cli::try_parse_from(["sniff", "bag"]).unwrap();
        assert_eq!(query.query.as_deref(), Some("bag"));
        let command = Cli::try_parse_from(["sniff", "config"]).unwrap();
        assert!(matches!(command.command, Some(Command::Config)));
    }
}
