//! Shell integration. A program cannot change the directory of the shell that
//! started it, so a shell function does the `cd`.
//!
//! The function hands sniff a temporary file in `SNIFF_CD_FILE`, sniff writes the
//! chosen path there, and the function moves to it. The terminal is left alone.

use std::{env, ffi::OsString, fs, path::Path};

use anyhow::{Context, Result};
use clap::ValueEnum;

pub const CD_FILE: &str = "SNIFF_CD_FILE";

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Shell {
    #[value(alias = "pwsh")]
    Powershell,
    Bash,
    Zsh,
}

/// The file to report the directory to, when run through the shell function.
pub fn cd_file() -> Option<OsString> {
    env::var_os(CD_FILE).filter(|file| !file.is_empty())
}

/// Asks the shell function to move to `directory`.
pub fn request_cd(file: &OsString, directory: &Path) -> Result<()> {
    fs::write(file, directory.to_string_lossy().as_bytes())
        .context("cannot tell the shell where to go")
}

pub fn init_script(shell: Shell, exe: &str) -> String {
    match shell {
        Shell::Powershell => format!(
            r#"function sniff {{
    $file = [System.IO.Path]::GetTempFileName()
    try {{
        $env:{CD_FILE} = $file
        & '{exe}' @args
        $dir = Get-Content -LiteralPath $file -Raw -Encoding UTF8
        if ($dir) {{ Set-Location -LiteralPath $dir }}
    }} finally {{
        Remove-Item Env:{CD_FILE} -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $file -ErrorAction SilentlyContinue
    }}
}}
"#,
            exe = exe.replace('\'', "''")
        ),
        // `status` is read-only in zsh, hence `code`.
        Shell::Bash | Shell::Zsh => format!(
            r#"sniff() {{
    local file dir code
    file="$(mktemp)" || return
    {CD_FILE}="$file" '{exe}' "$@"
    code=$?
    dir="$(cat "$file")"
    rm -f "$file"
    if [ -n "$dir" ]; then cd -- "$dir" || return; fi
    return "$code"
}}
"#,
            exe = exe.replace('\'', r"'\''")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_quotes_in_the_executable_path() {
        let powershell = init_script(Shell::Powershell, r"C:\it's\sniff.exe");
        assert!(powershell.contains(r"& 'C:\it''s\sniff.exe' @args"));
        let bash = init_script(Shell::Bash, "/it's/sniff");
        assert!(bash.contains(r#"'/it'\''s/sniff' "$@""#));
    }
}
