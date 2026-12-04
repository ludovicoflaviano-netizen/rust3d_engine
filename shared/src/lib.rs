use serde::{Deserialize, Serialize};
use std::path::Path;

/// Settings the launcher writes and the engine reads on startup.
/// Lives as `config.toml` next to the engine executable (or in the project
/// root during `cargo run`, since that's the working directory Cargo uses).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub vsync: bool,
    /// 0 = low, 1 = medium, 2 = high. Not wired to anything in the
    /// renderer yet — it's a slot for you to hook up (e.g. shadow
    /// resolution, MSAA sample count) as the engine grows.
    pub quality: u8,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            fullscreen: false,
            vsync: true,
            quality: 1,
        }
    }
}

pub const CONFIG_FILENAME: &str = "config.toml";

impl EngineConfig {
    /// Loads config.toml from the current working directory. Falls back to
    /// defaults (and logs why) if it's missing or malformed, rather than
    /// failing to start — the engine should always run even without the
    /// launcher having been used first.
    pub fn load() -> Self {
        let path = Path::new(CONFIG_FILENAME);
        match std::fs::read_to_string(path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(config) => config,
                Err(e) => {
                    log::warn!("config.toml malformed ({e}), using defaults");
                    Self::default()
                }
            },
            Err(_) => {
                log::info!("no config.toml found, using defaults");
                Self::default()
            }
        }
    }

    /// Writes this config to config.toml in the current working directory.
    pub fn save(&self) -> anyhow::Result<()> {
        let text = toml::to_string_pretty(self)?;
        std::fs::write(CONFIG_FILENAME, text)?;
        Ok(())
    }
}
