//! Finds Git repositories inside the configured folders.

use std::{
    collections::HashSet,
    fs,
    ops::ControlFlow,
    path::{Path, PathBuf},
};

use crate::{folders, repository::Repository};

/// Dependency and build folders, never searched.
const SKIPPED: [&str; 2] = ["node_modules", "target"];

/// Reports each repository as soon as it is found, until `found` returns `Break`.
///
/// A repository is a folder containing `.git` (a directory, or a file in worktrees).
/// Repositories are not searched for nested ones, except when they are a root.
/// Symbolic links are not followed, and unreadable folders are ignored.
pub fn scan(roots: &[PathBuf], mut found: impl FnMut(Repository) -> ControlFlow<()>) {
    let mut seen = HashSet::new();
    let mut pending: Vec<(PathBuf, bool)> = roots.iter().map(|r| (r.clone(), true)).collect();

    while let Some((dir, is_root)) = pending.pop() {
        let is_repository = dir.join(".git").exists();
        // Overlapping roots reach the same repository twice.
        if is_repository
            && seen.insert(folders::identity(&dir))
            && found(Repository::new(dir.clone())).is_break()
        {
            return;
        }
        if !is_root && (is_repository || is_skipped(&dir)) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|t| t.is_dir()) && entry.file_name() != ".git" {
                pending.push((entry.path(), false));
            }
        }
    }
}

fn is_skipped(dir: &Path) -> bool {
    dir.file_name()
        .is_some_and(|name| SKIPPED.iter().any(|skipped| name == *skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repository(base: &Path, path: &str) -> PathBuf {
        let dir = base.join(path);
        fs::create_dir_all(dir.join(".git")).unwrap();
        dir
    }

    fn found(roots: &[PathBuf]) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        scan(roots, |repository| {
            paths.push(repository.path);
            ControlFlow::Continue(())
        });
        paths.sort();
        paths
    }

    #[test]
    fn finds_nested_repositories() {
        let tmp = tempfile::tempdir().unwrap();
        let api = repository(tmp.path(), "api");
        let web = repository(tmp.path(), "work/deep/web");
        assert_eq!(found(&[tmp.path().into()]), vec![api, web]);
    }

    #[test]
    fn does_not_look_inside_repositories_or_dependencies() {
        let tmp = tempfile::tempdir().unwrap();
        let app = repository(tmp.path(), "app");
        repository(tmp.path(), "app/vendor/lib");
        repository(tmp.path(), "web/node_modules/pkg");
        assert_eq!(found(&[tmp.path().into()]), vec![app]);
    }

    #[test]
    fn looks_inside_a_root_that_is_a_repository() {
        let tmp = tempfile::tempdir().unwrap();
        let root = repository(tmp.path(), "home");
        let child = repository(tmp.path(), "home/child");
        assert_eq!(found(std::slice::from_ref(&root)), vec![root, child]);
    }

    #[test]
    fn accepts_git_file_and_repository_named_like_a_skipped_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let worktree = tmp.path().join("worktree");
        fs::create_dir_all(&worktree).unwrap();
        fs::write(worktree.join(".git"), "gitdir: elsewhere").unwrap();
        let target = repository(tmp.path(), "target");
        assert_eq!(found(&[tmp.path().into()]), vec![target, worktree]);
    }

    #[test]
    fn ignores_duplicates_and_missing_roots() {
        let tmp = tempfile::tempdir().unwrap();
        let app = repository(tmp.path(), "work/app");
        let roots = [
            tmp.path().into(),
            tmp.path().join("work"),
            tmp.path().join("nope"),
        ];
        assert_eq!(found(&roots), vec![app]);
    }

    #[cfg(windows)]
    #[test]
    fn roots_differing_only_in_case_do_not_duplicate() {
        let tmp = tempfile::tempdir().unwrap();
        repository(tmp.path(), "app");
        let upper = PathBuf::from(tmp.path().to_string_lossy().to_uppercase());
        assert_eq!(found(&[tmp.path().into(), upper]).len(), 1);
    }

    #[test]
    fn stops_when_asked() {
        let tmp = tempfile::tempdir().unwrap();
        repository(tmp.path(), "one");
        repository(tmp.path(), "two");
        let mut count = 0;
        scan(&[tmp.path().into()], |_| {
            count += 1;
            ControlFlow::Break(())
        });
        assert_eq!(count, 1);
    }
}
