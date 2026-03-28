use crate::types::AudioFormat;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub default_engine: String,
    pub default_voice: String,
    pub default_format: AudioFormat,
    pub default_speed: f32,
    pub default_pitch: f32,
    pub default_volume: f32,
    pub output_dir: PathBuf,
    pub max_concurrent_jobs: usize,
    pub fish_api_key: Option<String>,
    pub kokoro_endpoint: Option<String>,
    pub google_tts_api_key: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_engine: "edge-tts".to_string(),
            default_voice: "fr-FR-HenriNeural".to_string(),
            default_format: AudioFormat::Mp3,
            default_speed: 1.0,
            default_pitch: 0.0,
            default_volume: 1.0,
            output_dir: dirs::audio_dir()
                .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join("Music"))
                .join("tts-studio"),
            max_concurrent_jobs: 2,
            fish_api_key: None,
            kokoro_endpoint: None,
            google_tts_api_key: None,
        }
    }
}

impl Config {
    pub fn config_dir() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_default()
            .join(".tts-studio")
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.toml")
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path();
        if !path.exists() {
            let config = Config::default();
            config.save()?;
            return Ok(config);
        }

        let content =
            std::fs::read_to_string(&path).with_context(|| format!("Failed to read {}", path.display()))?;
        let config: Config =
            toml::from_str(&content).with_context(|| format!("Failed to parse {}", path.display()))?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let dir = Self::config_dir();
        std::fs::create_dir_all(&dir)?;

        let content = toml::to_string_pretty(self).context("Failed to serialize config")?;
        std::fs::write(Self::config_path(), content)?;
        Ok(())
    }

    pub fn ensure_output_dir(&self) -> Result<()> {
        std::fs::create_dir_all(&self.output_dir)
            .with_context(|| format!("Failed to create output dir {}", self.output_dir.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.default_engine, "edge-tts");
        assert_eq!(config.default_voice, "fr-FR-HenriNeural");
        assert_eq!(config.default_format, AudioFormat::Mp3);
        assert_eq!(config.default_speed, 1.0);
        assert_eq!(config.max_concurrent_jobs, 2);
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let config = Config::default();
        let toml_str = toml::to_string_pretty(&config).unwrap();
        let parsed: Config = toml::from_str(&toml_str).unwrap();
        assert_eq!(parsed.default_engine, config.default_engine);
        assert_eq!(parsed.default_format, config.default_format);
        assert_eq!(parsed.max_concurrent_jobs, config.max_concurrent_jobs);
    }
}
