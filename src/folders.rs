//! Folder listing used to choose where to search.

use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq)]
pub struct Folder {
    pub name: String,
    pub path: PathBuf,
    /// Repositories directly inside, or 1 if the folder is one itself.
    pub repositories: usize,
}

/// A form of the path that is equal for two spellings of the same folder.
pub fn identity(path: &Path) -> PathBuf {
    if cfg!(windows) {
        // Windows ignores case in file names.
        path.to_string_lossy().to_lowercase().into()
    } else {
        path.into()
    }
}

/// Visible subfolders of `dir`, sorted by name. `None` lists the drives.
pub fn list(dir: Option<&Path>) -> Vec<Folder> {
    let Some(dir) = dir else {
        return drives();
    };
    let mut folders: Vec<Folder> = subfolders(dir)
        .map(|path| Folder {
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            repositories: count_repositories(&path),
            path,
        })
        .collect();
    folders.sort_by_cached_key(|folder| folder.name.to_lowercase());
    folders
}

fn subfolders(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()) && !is_hidden(entry))
        .map(|entry| entry.path())
}

fn count_repositories(dir: &Path) -> usize {
    if dir.join(".git").exists() {
        return 1;
    }
    subfolders(dir)
        .filter(|child| child.join(".git").exists())
        .count()
}

fn is_hidden(entry: &fs::DirEntry) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const HIDDEN: u32 = 0x2;
        if entry
            .metadata()
            .is_ok_and(|m| m.file_attributes() & HIDDEN != 0)
        {
            return true;
        }
    }
    entry.file_name().to_string_lossy().starts_with(['.', '$'])
}

/// Drive letters on Windows, `/` elsewhere.
fn drives() -> Vec<Folder> {
    let candidates: Vec<String> = if cfg!(windows) {
        ('A'..='Z').map(|letter| format!("{letter}:\\")).collect()
    } else {
        vec!["/".to_string()]
    };
    candidates
        .into_iter()
        .filter(|drive| Path::new(drive).is_dir())
        .map(|drive| Folder {
            path: PathBuf::from(&drive),
            name: drive,
            repositories: 0,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_visible_folders_with_their_repository_count() {
        let tmp = tempfile::tempdir().unwrap();
        for dir in ["work/api/.git", "work/web/.git", "Solo/.git", ".cache"] {
            fs::create_dir_all(tmp.path().join(dir)).unwrap();
        }
        fs::write(tmp.path().join("file.txt"), "").unwrap();

        let listed: Vec<(String, usize)> = list(Some(tmp.path()))
            .into_iter()
            .map(|folder| (folder.name, folder.repositories))
            .collect();

        assert_eq!(listed, [("Solo".to_string(), 1), ("work".to_string(), 2)]);
    }
}
