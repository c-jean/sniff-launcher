//! Opens a repository in the configured editor.

use std::{path::Path, process::Command};

use anyhow::{Context, Result, ensure};

use crate::shell;

pub fn open(editor: &str, repository: &Path) -> Result<()> {
    // `which` resolves Windows extensions, such as `code.cmd`.
    let program = which::which(editor).with_context(|| format!("editor `{editor}` not found"))?;
    let status = Command::new(program)
        .arg(repository)
        .current_dir(repository)
        // Terminals opened from the editor must not inherit the request.
        .env_remove(shell::CD_FILE)
        .status()
        .with_context(|| format!("cannot start `{editor}`"))?;
    ensure!(status.success(), "`{editor}` exited with {status}");
    Ok(())
}
