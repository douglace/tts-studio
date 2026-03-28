use crate::engine::Engine;
use crate::types::{AudioData, AudioFormat, Gender, SynthRequest, Voice};
use anyhow::{Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const GOOGLE_TTS_BASE: &str = "https://texttospeech.googleapis.com/v1";

pub struct GoogleTtsEngine {
    client: Client,
    api_key: String,
}

impl GoogleTtsEngine {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
        }
    }
}

// --- List Voices types ---

#[derive(Debug, Deserialize)]
struct GoogleVoicesResponse {
    voices: Vec<GoogleVoice>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GoogleVoice {
    language_codes: Vec<String>,
    name: String,
    ssml_gender: String,
    #[serde(default)]
    natural_sample_rate_hertz: u32,
}

// --- Synthesize types ---

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GoogleSynthRequest {
    input: GoogleInput,
    voice: GoogleVoiceSelection,
    audio_config: GoogleAudioConfig,
}

#[derive(Debug, Serialize)]
struct GoogleInput {
    text: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GoogleVoiceSelection {
    language_code: String,
    name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GoogleAudioConfig {
    audio_encoding: String,
    speaking_rate: f32,
    pitch: f32,
    volume_gain_db: f32,
    sample_rate_hertz: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GoogleSynthResponse {
    audio_content: String, // base64 encoded
}

fn map_gender(ssml_gender: &str) -> Gender {
    match ssml_gender {
        "MALE" => Gender::Male,
        "FEMALE" => Gender::Female,
        _ => Gender::Neutral,
    }
}

/// Classify voice quality tier from voice name
fn voice_tier(name: &str) -> &str {
    if name.contains("Studio") {
        "Studio"
    } else if name.contains("Neural2") {
        "Neural2"
    } else if name.contains("Wavenet") || name.contains("WaveNet") {
        "WaveNet"
    } else if name.contains("Polyglot") {
        "Polyglot"
    } else if name.contains("News") {
        "News"
    } else {
        "Standard"
    }
}

#[async_trait]
impl Engine for GoogleTtsEngine {
    fn name(&self) -> &str {
        "google-tts"
    }

    fn requires_network(&self) -> bool {
        true
    }

    async fn list_voices(&self, lang: Option<&str>) -> Result<Vec<Voice>> {
        let mut url = format!("{}/voices?key={}", GOOGLE_TTS_BASE, self.api_key);
        if let Some(l) = lang {
            url.push_str(&format!("&languageCode={}", l));
        }

        let resp = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to fetch Google TTS voices")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("Google TTS API error {}: {}", status, body);
        }

        let data: GoogleVoicesResponse = resp.json().await
            .context("Failed to parse Google TTS voices response")?;

        let voices: Vec<Voice> = data.voices
            .into_iter()
            .filter(|v| {
                // Filter to higher quality voices by default (WaveNet, Neural2, Studio)
                let tier = voice_tier(&v.name);
                tier != "Standard"
            })
            .map(|v| {
                let lang = v.language_codes.first().cloned().unwrap_or_default();
                let tier = voice_tier(&v.name);
                let short_name = v.name.split('-').last().unwrap_or(&v.name);
                Voice {
                    id: v.name.clone(),
                    name: format!("{} ({})", short_name, tier),
                    lang,
                    gender: map_gender(&v.ssml_gender),
                    engine: "google-tts".to_string(),
                }
            })
            .collect();

        Ok(voices)
    }

    async fn synthesize(&self, request: &SynthRequest) -> Result<AudioData> {
        request.validate()?;

        // Convert volume 0.0-1.0 to volume_gain_db -10..+10
        let volume_gain_db = (request.volume - 0.5) * 20.0;

        let google_req = GoogleSynthRequest {
            input: GoogleInput {
                text: request.text.clone(),
            },
            voice: GoogleVoiceSelection {
                language_code: request.voice.lang.clone(),
                name: request.voice.id.clone(),
            },
            audio_config: GoogleAudioConfig {
                audio_encoding: "MP3".to_string(),
                speaking_rate: request.speed,
                pitch: request.pitch / 5.0, // our -50..+50 → Google's -10..+10 semitones
                volume_gain_db,
                sample_rate_hertz: None,
            },
        };

        let url = format!("{}/text:synthesize?key={}", GOOGLE_TTS_BASE, self.api_key);

        let resp = self.client
            .post(&url)
            .json(&google_req)
            .send()
            .await
            .context("Failed to call Google TTS")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("Google TTS error {}: {}", status, body);
        }

        let synth_resp: GoogleSynthResponse = resp.json().await
            .context("Failed to parse Google TTS response")?;

        // Decode base64 audio
        use base64::Engine as B64Engine;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(&synth_resp.audio_content)
            .context("Failed to decode Google TTS audio (base64)")?;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_google_engine_name() {
        let engine = GoogleTtsEngine::new("test-key".to_string());
        assert_eq!(engine.name(), "google-tts");
        assert!(engine.requires_network());
    }

    #[test]
    fn test_map_gender() {
        assert_eq!(map_gender("MALE"), Gender::Male);
        assert_eq!(map_gender("FEMALE"), Gender::Female);
        assert_eq!(map_gender("NEUTRAL"), Gender::Neutral);
    }

    #[test]
    fn test_voice_tier() {
        assert_eq!(voice_tier("fr-FR-Wavenet-A"), "WaveNet");
        assert_eq!(voice_tier("en-US-Neural2-A"), "Neural2");
        assert_eq!(voice_tier("en-US-Studio-M"), "Studio");
        assert_eq!(voice_tier("fr-FR-Standard-A"), "Standard");
    }

    #[test]
    fn test_synth_request_serialization() {
        let req = GoogleSynthRequest {
            input: GoogleInput { text: "Hello".to_string() },
            voice: GoogleVoiceSelection {
                language_code: "en-US".to_string(),
                name: "en-US-Wavenet-A".to_string(),
            },
            audio_config: GoogleAudioConfig {
                audio_encoding: "MP3".to_string(),
                speaking_rate: 1.0,
                pitch: 0.0,
                volume_gain_db: 0.0,
                sample_rate_hertz: None,
            },
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"audioEncoding\":\"MP3\""));
        assert!(json.contains("\"languageCode\":\"en-US\""));
        assert!(json.contains("\"speakingRate\":1.0"));
    }
}
