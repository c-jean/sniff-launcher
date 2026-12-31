//! User preferences, stored as TOML.

use std::{
    env, fs, io,
    path::{self, Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::folders;

/// How the repository list is shown.
#[derive(Debug, Clone, Copy, Default, PartialEq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ListLayout {
    /// A compact list below the prompt
    #[default]
    Inline,
    /// The whole terminal
    Fullscreen,
}

/// Colors of the interface.
#[derive(Debug, Clone, Copy, Default, PartialEq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeName {
    /// Leather, copper and gold
    #[default]
    #[value(alias = "hound", alias = "classic", alias = "tokyo")]
    #[serde(alias = "hound", alias = "classic", alias = "tokyo")]
    Bloodhound,
    /// Steel blue and silver
    #[value(alias = "snoopy", alias = "plain", alias = "mono")]
    #[serde(alias = "snoopy", alias = "plain", alias = "mono")]
    Midnight,
    /// Moss and olive
    #[value(alias = "droopy")]
    #[serde(alias = "droopy")]
    Moss,
    /// Dark leather, for light terminals
    Daylight,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Folders searched for repositories.
    pub roots: Vec<PathBuf>,
    /// Command used to open a repository.
    pub editor: String,
    pub layout: ListLayout,
    /// Whether the mascot moves.
    pub animation: bool,
    pub theme: ThemeName,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            editor: "code".to_string(),
            layout: ListLayout::default(),
            animation: true,
            theme: ThemeName::default(),
        }
    }
}

impl Config {
    /// The `SNIFF_CONFIG` environment variable overrides the default location.
    pub fn path() -> Result<PathBuf> {
        if let Some(path) = env::var_os("SNIFF_CONFIG") {
            return Ok(path.into());
        }
        let dir = dirs::config_dir().context("cannot find the configuration directory")?;
        Ok(dir.join("sniff").join("config.toml"))
    }

    /// A missing file yields the default configuration.
    pub fn load(path: &Path) -> Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => {
                toml::from_str(&text).with_context(|| format!("invalid {}", path.display()))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        fs::write(path, toml::to_string(self)?)
            .with_context(|| format!("cannot write {}", path.display()))
    }

    /// Adds an existing folder, stored as an absolute path.
    pub fn add_root(&mut self, folder: &str) -> Result<PathBuf> {
        let root = absolute(folder)?;
        ensure!(root.is_dir(), "folder not found: {}", root.display());
        let added = folders::identity(&root);
        if !self.roots.iter().any(|r| folders::identity(r) == added) {
            self.roots.push(root.clone());
        }
        Ok(root)
    }

    /// Returns `false` if the folder was not configured.
    pub fn remove_root(&mut self, folder: &str) -> Result<bool> {
        let root = folders::identity(&absolute(folder)?);
        let before = self.roots.len();
        self.roots.retain(|r| folders::identity(r) != root);
        Ok(self.roots.len() != before)
    }
}

/// Accepts `~` and surrounding quotes, as found in paths pasted on Windows.
fn absolute(folder: &str) -> Result<PathBuf> {
    let folder = folder.trim().trim_matches('"');
    let path = match (folder.strip_prefix('~'), dirs::home_dir()) {
        (Some(rest), Some(home)) if rest.is_empty() || rest.starts_with(['/', '\\']) => {
            home.join(rest.trim_start_matches(['/', '\\']))
        }
        _ => PathBuf::from(folder),
    };
    // `components` drops the trailing separator, so `x` and `x/` are the same folder.
    Ok(path::absolute(path)?.components().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_gives_defaults() {
        let tmp = tempfile::tempdir().unwrap();
        let config = Config::load(&tmp.path().join("config.toml")).unwrap();
        assert_eq!(config, Config::default());
    }

    #[test]
    fn saves_and_loads() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("sub").join("config.toml");
        let mut config = Config::default();
        config.add_root(tmp.path().to_str().unwrap()).unwrap();
        config.save(&file).unwrap();
        assert_eq!(Config::load(&file).unwrap(), config);
    }

    #[test]
    fn adds_each_root_once_and_removes_it() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().to_str().unwrap();
        let mut config = Config::default();
        config.add_root(folder).unwrap();
        config.add_root(&format!("\"{folder}/\"")).unwrap();
        assert_eq!(config.roots.len(), 1);
        assert!(config.remove_root(folder).unwrap());
        assert!(!config.remove_root(folder).unwrap());
    }

    #[test]
    fn layout_is_inline_unless_chosen() {
        let old: Config = toml::from_str("editor = 'vim'").unwrap();
        assert_eq!(old.layout, ListLayout::Inline);
        let chosen: Config = toml::from_str("layout = 'fullscreen'").unwrap();
        assert_eq!(chosen.layout, ListLayout::Fullscreen);
    }

    #[test]
    fn themes_renamed_since_earlier_versions_still_load() {
        for (old, new) in [
            ("hound", ThemeName::Bloodhound),
            ("snoopy", ThemeName::Midnight),
            ("droopy", ThemeName::Moss),
        ] {
            let config: Config = toml::from_str(&format!("theme = '{old}'")).unwrap();
            assert_eq!(config.theme, new);
        }
    }

    #[cfg(windows)]
    #[test]
    fn case_does_not_make_a_different_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().to_str().unwrap();
        let mut config = Config::default();
        config.add_root(folder).unwrap();
        config.add_root(&folder.to_uppercase()).unwrap();
        assert_eq!(config.roots.len(), 1);
        assert!(config.remove_root(&folder.to_uppercase()).unwrap());
    }

    #[test]
    fn rejects_missing_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let missing = tmp.path().join("nope");
        let result = Config::default().add_root(missing.to_str().unwrap());
        assert!(result.is_err());
    }
}
