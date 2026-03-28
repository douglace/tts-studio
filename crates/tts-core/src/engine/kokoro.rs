use crate::engine::Engine;
use crate::types::{AudioData, AudioFormat, Gender, SynthRequest, Voice};
use anyhow::{Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};

pub struct KokoroEngine {
    client: Client,
    endpoint: String,
}

impl KokoroEngine {
    pub fn new(endpoint: String) -> Self {
        // Remove trailing slash
        let endpoint = endpoint.trim_end_matches('/').to_string();
        Self {
            client: Client::new(),
            endpoint,
        }
    }
}

// Kokoro voices response (OpenAI-compatible)
#[derive(Debug, Deserialize)]
struct VoicesResponse {
    voices: Vec<KokoroVoice>,
}

#[derive(Debug, Deserialize)]
struct KokoroVoice {
    id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    gender: Option<String>,
}

// OpenAI-compatible speech request
#[derive(Debug, Serialize)]
struct SpeechRequest {
    model: String,
    input: String,
    voice: String,
    response_format: String,
    speed: f32,
}

// Language code mapping for Kokoro voices
fn detect_lang_from_voice_id(id: &str) -> String {
    if id.starts_with("af_") || id.starts_with("am_") {
        "en-US".to_string()
    } else if id.starts_with("bf_") || id.starts_with("bm_") {
        "en-GB".to_string()
    } else if id.starts_with("ff_") || id.starts_with("fm_") {
        "fr-FR".to_string()
    } else if id.starts_with("jf_") || id.starts_with("jm_") {
        "ja-JP".to_string()
    } else if id.starts_with("zf_") || id.starts_with("zm_") {
        "zh-CN".to_string()
    } else if id.starts_with("hf_") || id.starts_with("hm_") {
        "hi-IN".to_string()
    } else if id.starts_with("kf_") || id.starts_with("km_") {
        "ko-KR".to_string()
    } else if id.starts_with("ef_") || id.starts_with("em_") {
        "es-ES".to_string()
    } else {
        "en-US".to_string()
    }
}

fn detect_gender_from_voice_id(id: &str) -> Gender {
    let parts: Vec<&str> = id.split('_').collect();
    if let Some(prefix) = parts.first() {
        if prefix.ends_with('f') {
            return Gender::Female;
        } else if prefix.ends_with('m') {
            return Gender::Male;
        }
    }
    Gender::Neutral
}

#[async_trait]
impl Engine for KokoroEngine {
    fn name(&self) -> &str {
        "kokoro"
    }

    fn requires_network(&self) -> bool {
        false // local server
    }

    async fn list_voices(&self, lang: Option<&str>) -> Result<Vec<Voice>> {
        // Try the /v1/audio/voices endpoint
        let resp = self.client
            .get(format!("{}/v1/audio/voices", self.endpoint))
            .send()
            .await
            .context("Failed to connect to Kokoro server. Is Kokoro-FastAPI running?")?;

        if !resp.status().is_success() {
            // Fallback: return a hardcoded list of common Kokoro voices
            return Ok(get_default_kokoro_voices(lang));
        }

        let body = resp.text().await.unwrap_or_default();

        // Try parsing as VoicesResponse, fall back to default voices
        if let Ok(voices_resp) = serde_json::from_str::<VoicesResponse>(&body) {
            let voices: Vec<Voice> = voices_resp.voices
                .into_iter()
                .filter(|v| {
                    if let Some(l) = lang {
                        let detected = detect_lang_from_voice_id(&v.id);
                        let voice_lang = v.language.as_deref().unwrap_or(&detected);
                        voice_lang.to_lowercase().starts_with(&l.to_lowercase())
                    } else {
                        true
                    }
                })
                .map(|v| {
                    let lang_str = v.language.unwrap_or_else(|| detect_lang_from_voice_id(&v.id));
                    let gender = v.gender.as_deref()
                        .map(|g| match g.to_lowercase().as_str() {
                            "male" => Gender::Male,
                            "female" => Gender::Female,
                            _ => detect_gender_from_voice_id(&v.id),
                        })
                        .unwrap_or_else(|| detect_gender_from_voice_id(&v.id));
                    Voice {
                        id: v.id.clone(),
                        name: v.name.unwrap_or_else(|| v.id.clone()),
                        lang: lang_str,
                        gender,
                        engine: "kokoro".to_string(),
                    }
                })
                .collect();
            Ok(voices)
        } else {
            Ok(get_default_kokoro_voices(lang))
        }
    }

    async fn synthesize(&self, request: &SynthRequest) -> Result<AudioData> {
        request.validate()?;

        let speech_req = SpeechRequest {
            model: "kokoro".to_string(),
            input: request.text.clone(),
            voice: request.voice.id.clone(),
            response_format: "mp3".to_string(),
            speed: request.speed,
        };

        let resp = self.client
            .post(format!("{}/v1/audio/speech", self.endpoint))
            .json(&speech_req)
            .send()
            .await
            .context("Failed to connect to Kokoro server. Is Kokoro-FastAPI running?")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("Kokoro TTS error {}: {}", status, body);
        }

        let bytes = resp.bytes().await
            .context("Failed to read Kokoro TTS response")?
            .to_vec();

        Ok(AudioData {
            bytes,
            format: AudioFormat::Mp3,
            sample_rate: 24000,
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

/// Default Kokoro v1.0 voices (hardcoded fallback when server doesn't list them)
fn get_default_kokoro_voices(lang: Option<&str>) -> Vec<Voice> {
    let all = vec![
        // American English
        ("af_heart", "Heart", "en-US", Gender::Female),
        ("af_nicole", "Nicole", "en-US", Gender::Female),
        ("af_sarah", "Sarah", "en-US", Gender::Female),
        ("af_sky", "Sky", "en-US", Gender::Female),
        ("am_adam", "Adam", "en-US", Gender::Male),
        ("am_michael", "Michael", "en-US", Gender::Male),
        // British English
        ("bf_emma", "Emma", "en-GB", Gender::Female),
        ("bf_isabella", "Isabella", "en-GB", Gender::Female),
        ("bm_george", "George", "en-GB", Gender::Male),
        ("bm_lewis", "Lewis", "en-GB", Gender::Male),
        // French
        ("ff_siwis", "Siwis", "fr-FR", Gender::Female),
        // Japanese
        ("jf_alpha", "Alpha", "ja-JP", Gender::Female),
        ("jm_omega", "Omega", "ja-JP", Gender::Male),
        // Chinese
        ("zf_xiaobei", "Xiaobei", "zh-CN", Gender::Female),
        ("zm_yunjian", "Yunjian", "zh-CN", Gender::Male),
        // Hindi
        ("hf_aarti", "Aarti", "hi-IN", Gender::Female),
        ("hm_pawan", "Pawan", "hi-IN", Gender::Male),
        // Korean
        ("kf_yuna", "Yuna", "ko-KR", Gender::Female),
        // Spanish
        ("ef_dora", "Dora", "es-ES", Gender::Female),
        ("em_alex", "Alex", "es-ES", Gender::Male),
    ];

    all.into_iter()
        .filter(|(_, _, l, _)| {
            lang.map(|f| l.to_lowercase().starts_with(&f.to_lowercase())).unwrap_or(true)
        })
        .map(|(id, name, l, gender)| Voice {
            id: id.to_string(),
            name: name.to_string(),
            lang: l.to_string(),
            gender,
            engine: "kokoro".to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kokoro_engine_name() {
        let engine = KokoroEngine::new("http://localhost:8880".to_string());
        assert_eq!(engine.name(), "kokoro");
        assert!(!engine.requires_network());
    }

    #[test]
    fn test_detect_lang_from_voice_id() {
        assert_eq!(detect_lang_from_voice_id("af_heart"), "en-US");
        assert_eq!(detect_lang_from_voice_id("bf_emma"), "en-GB");
        assert_eq!(detect_lang_from_voice_id("ff_siwis"), "fr-FR");
        assert_eq!(detect_lang_from_voice_id("jf_alpha"), "ja-JP");
    }

    #[test]
    fn test_detect_gender_from_voice_id() {
        assert_eq!(detect_gender_from_voice_id("af_heart"), Gender::Female);
        assert_eq!(detect_gender_from_voice_id("am_adam"), Gender::Male);
        assert_eq!(detect_gender_from_voice_id("unknown"), Gender::Neutral);
    }

    #[test]
    fn test_default_voices_all() {
        let voices = get_default_kokoro_voices(None);
        assert!(voices.len() >= 15);
    }

    #[test]
    fn test_default_voices_filtered() {
        let fr = get_default_kokoro_voices(Some("fr"));
        assert!(fr.iter().all(|v| v.lang.starts_with("fr")));
        assert!(!fr.is_empty());

        let en = get_default_kokoro_voices(Some("en"));
        assert!(en.iter().all(|v| v.lang.starts_with("en")));
    }

    #[test]
    fn test_speech_request_serialization() {
        let req = SpeechRequest {
            model: "kokoro".to_string(),
            input: "Hello".to_string(),
            voice: "af_heart".to_string(),
            response_format: "mp3".to_string(),
            speed: 1.0,
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"model\":\"kokoro\""));
        assert!(json.contains("\"voice\":\"af_heart\""));
    }

    #[test]
    fn test_endpoint_trailing_slash_removed() {
        let engine = KokoroEngine::new("http://localhost:8880/".to_string());
        assert_eq!(engine.endpoint, "http://localhost:8880");
    }
}
