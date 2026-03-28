use crate::engine::Engine;
use crate::types::{AudioData, AudioFormat, Gender, SynthRequest, Voice};
use anyhow::{Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const FISH_API_BASE: &str = "https://api.fish.audio";

pub struct FishSpeechEngine {
    client: Client,
    api_key: String,
}

impl FishSpeechEngine {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
        }
    }
}

#[derive(Debug, Deserialize)]
struct FishModel {
    #[serde(rename = "_id")]
    id: String,
    title: String,
    languages: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct FishModelsResponse {
    items: Vec<FishModel>,
}

#[derive(Debug, Serialize)]
struct FishTtsRequest {
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reference_id: Option<String>,
    format: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    prosody: Option<FishProsody>,
}

#[derive(Debug, Serialize)]
struct FishProsody {
    speed: f32,
    volume: f32,
}

#[async_trait]
impl Engine for FishSpeechEngine {
    fn name(&self) -> &str {
        "fish-speech"
    }

    fn requires_network(&self) -> bool {
        true
    }

    async fn list_voices(&self, lang: Option<&str>) -> Result<Vec<Voice>> {
        // Fish Audio lists public models via GET /v1/models
        let resp = self.client
            .get(format!("{}/v1/models", FISH_API_BASE))
            .bearer_auth(&self.api_key)
            .query(&[("page_size", "50"), ("sort", "score")])
            .send()
            .await
            .context("Failed to fetch Fish Audio models")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("Fish Audio API error {}: {}", status, body);
        }

        let models: FishModelsResponse = resp.json().await
            .context("Failed to parse Fish Audio models response")?;

        let voices: Vec<Voice> = models.items
            .into_iter()
            .filter(|m| {
                if let Some(l) = lang {
                    m.languages.as_ref()
                        .map(|langs| langs.iter().any(|ml| ml.to_lowercase().contains(&l.to_lowercase())))
                        .unwrap_or(true) // include if no language info
                } else {
                    true
                }
            })
            .map(|m| {
                let lang_str = m.languages
                    .as_ref()
                    .and_then(|l| l.first().cloned())
                    .unwrap_or_else(|| "multi".to_string());
                Voice {
                    id: m.id,
                    name: m.title,
                    lang: lang_str,
                    gender: Gender::Neutral, // Fish Audio doesn't expose gender
                    engine: "fish-speech".to_string(),
                }
            })
            .collect();

        Ok(voices)
    }

    async fn synthesize(&self, request: &SynthRequest) -> Result<AudioData> {
        request.validate()?;

        let fish_req = FishTtsRequest {
            text: request.text.clone(),
            reference_id: Some(request.voice.id.clone()),
            format: "mp3".to_string(),
            prosody: Some(FishProsody {
                speed: request.speed,
                volume: request.volume,
            }),
        };

        let resp = self.client
            .post(format!("{}/v1/tts", FISH_API_BASE))
            .bearer_auth(&self.api_key)
            .json(&fish_req)
            .send()
            .await
            .context("Failed to call Fish Audio TTS")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("Fish Audio TTS error {}: {}", status, body);
        }

        let bytes = resp.bytes().await
            .context("Failed to read Fish Audio TTS response")?
            .to_vec();

        Ok(AudioData {
            bytes,
            format: AudioFormat::Mp3,
            sample_rate: 44100,
        })
    }

    async fn preview(&self, voice: &Voice, sample_text: &str) -> Result<AudioData> {
        let request = SynthRequest {
            text: sample_text.to_string(),
            voice: voice.clone(),
            speed: 1.0,
            pitch: 0.0,
            volume: 1.0,
            output_format: AudioFormat::Mp3,
        };
        self.synthesize(&request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fish_engine_name() {
        let engine = FishSpeechEngine::new("test-key".to_string());
        assert_eq!(engine.name(), "fish-speech");
        assert!(engine.requires_network());
    }

    #[test]
    fn test_fish_tts_request_serialization() {
        let req = FishTtsRequest {
            text: "Hello".to_string(),
            reference_id: Some("abc123".to_string()),
            format: "mp3".to_string(),
            prosody: Some(FishProsody { speed: 1.0, volume: 1.0 }),
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"text\":\"Hello\""));
        assert!(json.contains("\"reference_id\":\"abc123\""));
    }
}
