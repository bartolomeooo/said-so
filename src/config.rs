use crate::audio::Microphone;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_SHORTCUT: &str =
    if cfg!(target_os = "macos") { "Alt+Space" } else { "Ctrl+Alt+Space" };

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub microphone: Option<Microphone>,
    pub shortcut: String,
    pub language: Option<String>,
    pub animations: Option<bool>,
    pub prepared_for: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            microphone: None,
            shortcut: DEFAULT_SHORTCUT.into(),
            language: None,
            animations: None,
            prepared_for: None,
        }
    }
}

impl Config {
    pub fn path() -> Result<PathBuf> {
        Ok(dirs::config_dir().context("There is no settings folder.")?.join("said-so/config.json"))
    }

    pub fn load(path: &Path) -> Self {
        let Ok(text) = fs::read_to_string(path) else { return Self::default() };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            let _ = fs::rename(path, path.with_extension("json.broken"));
            Self::default()
        })
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let fresh = path.with_extension("json.new");
        fs::write(&fresh, serde_json::to_string_pretty(self)?)?;
        fs::rename(&fresh, path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_restart_and_damage() {
        let folder = std::env::temp_dir().join(format!("said-so-config-{}", std::process::id()));
        let path = folder.join("config.json");
        assert_eq!(Config::load(&path), Config::default());

        let config = Config { language: Some("pl".into()), ..Config::default() };
        config.save(&path).unwrap();
        assert_eq!(Config::load(&path), config);

        fs::write(&path, r#"{"language":"en"}"#).unwrap();
        assert_eq!(Config::load(&path).shortcut, DEFAULT_SHORTCUT);

        fs::write(&path, "{").unwrap();
        assert_eq!(Config::load(&path), Config::default());
        assert!(path.with_extension("json.broken").exists());
        fs::remove_dir_all(folder).unwrap();
    }
}
