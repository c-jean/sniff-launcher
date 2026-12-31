//! A local Git repository.

use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Repository {
    /// Folder name, shown in the list and used for filtering.
    pub name: String,
    pub path: PathBuf,
    /// Last commit, checkout, merge or pull made here, when it can be known.
    pub last_activity: Option<SystemTime>,
    /// What that was, as Git describes it: `commit: fix login`.
    pub last_action: Option<String>,
    /// Checked out branch, or the short commit id when detached.
    pub branch: Option<String>,
    /// Name of the main repository, when this is one of its worktrees.
    pub worktree_of: Option<String>,
}

impl Repository {
    pub fn new(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        let git_dir = git_dir(&path);
        let git_dir = git_dir.as_deref();
        let (last_activity, last_action) = git_dir.and_then(last_entry).unzip();
        Self {
            name,
            last_activity,
            last_action,
            branch: git_dir.and_then(branch),
            worktree_of: git_dir.and_then(worktree_of),
            path,
        }
    }
}

/// Date and message of the newest reflog entry. File dates are not reliable:
/// tools that only look at the repository also rewrite files such as the index.
fn last_entry(git_dir: &Path) -> Option<(SystemTime, String)> {
    let log = fs::read(git_dir.join("logs").join("HEAD")).ok()?;
    let log = String::from_utf8_lossy(&log);
    // `<old> <new> <name> <email> <seconds> <zone>\t<message>`
    let (entry, message) = log.lines().last()?.split_once('\t')?;
    let seconds = entry.split_whitespace().rev().nth(1)?.parse().ok()?;
    let date = UNIX_EPOCH + Duration::from_secs(seconds);
    Some((date, message.to_string()))
}

fn branch(git_dir: &Path) -> Option<String> {
    let head = fs::read_to_string(git_dir.join("HEAD")).ok()?;
    let head = head.trim();
    match head.strip_prefix("ref: refs/heads/") {
        Some(branch) => Some(branch.to_string()),
        None => head.get(..7).map(str::to_string),
    }
}

/// The Git folder of a worktree is `<main>/.git/worktrees/<name>`.
fn worktree_of(git_dir: &Path) -> Option<String> {
    let worktrees = git_dir.parent()?;
    if worktrees.file_name()? != "worktrees" {
        return None;
    }
    let main = worktrees.parent()?.parent()?.file_name()?;
    Some(main.to_string_lossy().into_owned())
}

/// In worktrees and submodules `.git` is a file pointing to the real folder.
fn git_dir(repository: &Path) -> Option<PathBuf> {
    let git = repository.join(".git");
    if git.is_dir() {
        return Some(git);
    }
    let pointer = fs::read_to_string(git).ok()?;
    Some(repository.join(pointer.strip_prefix("gitdir:")?.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRY: &str = "0000 1111 Ann Lee <ann@example.com> 1700000000 +0100\tcommit: x\n";

    fn date() -> Option<SystemTime> {
        Some(UNIX_EPOCH + Duration::from_secs(1_700_000_000))
    }

    #[test]
    fn takes_the_activity_date_from_the_reflog() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join(".git/logs")).unwrap();
        fs::write(tmp.path().join(".git/logs/HEAD"), ENTRY).unwrap();
        fs::write(tmp.path().join(".git/index"), "touched now").unwrap();
        assert_eq!(Repository::new(tmp.path().into()).last_activity, date());
    }

    #[test]
    fn follows_the_git_file_of_a_worktree() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("real/logs")).unwrap();
        fs::write(tmp.path().join("real/logs/HEAD"), ENTRY).unwrap();
        fs::create_dir(tmp.path().join("tree")).unwrap();
        fs::write(tmp.path().join("tree/.git"), "gitdir: ../real\n").unwrap();
        let repository = Repository::new(tmp.path().join("tree"));
        assert_eq!(repository.last_activity, date());
    }

    #[test]
    fn reads_branch_last_action_and_worktree() {
        let tmp = tempfile::tempdir().unwrap();
        let git = tmp.path().join("erp/.git/worktrees/erp-wt1");
        fs::create_dir_all(git.join("logs")).unwrap();
        fs::write(git.join("logs/HEAD"), ENTRY).unwrap();
        fs::write(git.join("HEAD"), "ref: refs/heads/feature/login\n").unwrap();
        fs::create_dir(tmp.path().join("erp-wt1")).unwrap();
        let pointer = format!("gitdir: {}", git.display());
        fs::write(tmp.path().join("erp-wt1/.git"), pointer).unwrap();

        let repository = Repository::new(tmp.path().join("erp-wt1"));

        assert_eq!(repository.branch.as_deref(), Some("feature/login"));
        assert_eq!(repository.last_action.as_deref(), Some("commit: x"));
        assert_eq!(repository.worktree_of.as_deref(), Some("erp"));
    }

    #[test]
    fn has_no_date_without_history() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join(".git")).unwrap();
        assert_eq!(Repository::new(tmp.path().into()).last_activity, None);
    }
}
