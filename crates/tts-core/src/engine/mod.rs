pub mod edge_tts;
pub mod fish_speech;
pub mod google_tts;
pub mod kokoro;

use crate::types::{AudioData, SynthRequest, Voice};
use anyhow::Result;
use async_trait::async_trait;
use std::collections::HashMap;

#[async_trait]
pub trait Engine: Send + Sync {
    fn name(&self) -> &str;
    fn requires_network(&self) -> bool;
    async fn list_voices(&self, lang: Option<&str>) -> Result<Vec<Voice>>;
    async fn synthesize(&self, request: &SynthRequest) -> Result<AudioData>;
    async fn preview(&self, voice: &Voice, sample_text: &str) -> Result<AudioData>;
}

pub struct EngineRegistry {
    engines: HashMap<String, Box<dyn Engine>>,
}

impl EngineRegistry {
    pub fn new() -> Self {
        Self {
            engines: HashMap::new(),
        }
    }

    pub fn register(&mut self, engine: Box<dyn Engine>) {
        self.engines.insert(engine.name().to_string(), engine);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Engine> {
        self.engines.get(name).map(|e| e.as_ref())
    }

    pub fn list(&self) -> Vec<&str> {
        self.engines.keys().map(|k| k.as_str()).collect()
    }

    pub async fn all_voices(&self, lang: Option<&str>) -> Result<Vec<Voice>> {
        let mut voices = Vec::new();
        for engine in self.engines.values() {
            match engine.list_voices(lang).await {
                Ok(v) => voices.extend(v),
                Err(e) => eprintln!("Warning: engine {} failed to list voices: {}", engine.name(), e),
            }
        }
        Ok(voices)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{AudioFormat, Gender};

    struct MockEngine;

    #[async_trait]
    impl Engine for MockEngine {
        fn name(&self) -> &str { "mock" }
        fn requires_network(&self) -> bool { false }

        async fn list_voices(&self, lang: Option<&str>) -> Result<Vec<Voice>> {
            let voices = vec![
                Voice {
                    id: "mock-fr".to_string(),
                    name: "MockFR".to_string(),
                    lang: "fr-FR".to_string(),
                    gender: Gender::Male,
                    engine: "mock".to_string(),
                },
                Voice {
                    id: "mock-en".to_string(),
                    name: "MockEN".to_string(),
                    lang: "en-US".to_string(),
                    gender: Gender::Female,
                    engine: "mock".to_string(),
                },
            ];
            match lang {
                Some(l) => Ok(voices.into_iter().filter(|v| v.lang.starts_with(l)).collect()),
                None => Ok(voices),
            }
        }

        async fn synthesize(&self, _request: &SynthRequest) -> Result<AudioData> {
            Ok(AudioData { bytes: vec![0u8; 100], format: AudioFormat::Wav, sample_rate: 22050 })
        }

        async fn preview(&self, _voice: &Voice, _sample_text: &str) -> Result<AudioData> {
            Ok(AudioData { bytes: vec![0u8; 50], format: AudioFormat::Wav, sample_rate: 22050 })
        }
    }

    #[test]
    fn test_registry_register_and_list() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(MockEngine));
        assert_eq!(registry.list(), vec!["mock"]);
    }

    #[test]
    fn test_registry_get() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(MockEngine));
        let engine = registry.get("mock");
        assert!(engine.is_some());
        assert_eq!(engine.unwrap().name(), "mock");
        assert!(registry.get("nonexistent").is_none());
    }

    #[tokio::test]
    async fn test_registry_all_voices() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(MockEngine));
        let voices = registry.all_voices(None).await.unwrap();
        assert_eq!(voices.len(), 2);
    }

    #[tokio::test]
    async fn test_registry_all_voices_filtered() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(MockEngine));
        let voices = registry.all_voices(Some("fr")).await.unwrap();
        assert_eq!(voices.len(), 1);
        assert_eq!(voices[0].lang, "fr-FR");
    }
}
