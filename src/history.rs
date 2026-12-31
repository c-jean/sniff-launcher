//! Remembers when each repository was opened, which counts as activity.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct History {
    #[serde(default)]
    visits: BTreeMap<String, Visit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Visit {
    /// Seconds since the Unix epoch.
    last: u64,
}

impl History {
    /// Losing the history only affects the order, so a bad file is not an error.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, toml::to_string(self)?)
            .with_context(|| format!("cannot write {}", path.display()))
    }

    pub fn record(&mut self, repository: &Path, now: SystemTime) {
        let last = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        self.visits.insert(key(repository), Visit { last });
    }

    pub fn last_opened(&self, repository: &Path) -> Option<SystemTime> {
        let visit = self.visits.get(&key(repository))?;
        Some(UNIX_EPOCH + Duration::from_secs(visit.last))
    }

    /// The history lives next to the configuration file.
    pub fn path(config: &Path) -> PathBuf {
        config.with_file_name("history.toml")
    }
}

fn key(repository: &Path) -> String {
    repository.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_the_last_time_and_survives_a_broken_file() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("history.toml");
        let repository = Path::new(r"C:\code\api");
        let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let mut history = History::default();
        history.record(repository, now);
        history.save(&file).unwrap();
        assert_eq!(History::load(&file).last_opened(repository), Some(now));

        fs::write(&file, "not toml [").unwrap();
        assert_eq!(History::load(&file).last_opened(repository), None);
    }

    #[test]
    fn reads_the_history_written_by_earlier_versions() {
        let history: History = toml::from_str("[visits.api]\ncount = 3\nlast = 5").unwrap();
        let expected = UNIX_EPOCH + Duration::from_secs(5);
        assert_eq!(history.last_opened(Path::new("api")), Some(expected));
    }
}
