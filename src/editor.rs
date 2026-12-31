//! Opens a repository in the configured editor.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, bail, ensure};

use crate::shell;

/// Splits the configured command into the program to run and its options.
///
/// The program is the longest leading part that exists, so a path with spaces
/// works with or without quotes.
pub fn resolve(command: &str) -> Result<(PathBuf, Vec<&str>)> {
    let command = command.trim();
    // Where the program could end: the whole text first, then before each space.
    let ends = command.rmatch_indices(char::is_whitespace).map(|(i, _)| i);
    for end in std::iter::once(command.len()).chain(ends) {
        let (program, options) = command.split_at(end);
        // `which` resolves Windows extensions, such as `code.cmd`.
        if let Ok(program) = which::which(program.trim().trim_matches('"')) {
            return Ok((program, options.split_whitespace().collect()));
        }
    }
    bail!("editor not found: `{command}`")
}

pub fn open(editor: &str, repository: &Path) -> Result<()> {
    let (program, options) = resolve(editor)?;
    let status = Command::new(program)
        .args(options)
        .arg(repository)
        .current_dir(repository)
        // Terminals opened from the editor must not inherit the request.
        .env_remove(shell::CD_FILE)
        .status()
        .with_context(|| format!("cannot start `{editor}`"))?;
    ensure!(status.success(), "`{editor}` exited with {status}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program that certainly exists: the one running these tests.
    fn program() -> String {
        std::env::current_exe().unwrap().display().to_string()
    }

    #[test]
    fn accepts_options_after_the_program() {
        let command = format!("{} -n --wait", program());
        assert_eq!(resolve(&command).unwrap().1, ["-n", "--wait"]);
        assert!(resolve(&program()).unwrap().1.is_empty());
    }

    #[test]
    fn accepts_a_path_with_spaces_and_options() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("my editor");
        std::fs::create_dir(&folder).unwrap();
        let copy = folder.join(format!("editor{}", std::env::consts::EXE_SUFFIX));
        std::fs::copy(std::env::current_exe().unwrap(), &copy).unwrap();
        for command in [
            format!("{} -n", copy.display()),
            format!("\"{}\" -n", copy.display()),
        ] {
            assert_eq!(resolve(&command).unwrap().1, ["-n"]);
        }
    }

    #[test]
    fn rejects_unknown_or_empty_commands() {
        assert!(resolve("no-such-editor-anywhere -n").is_err());
        assert!(resolve("  ").is_err());
    }
}
