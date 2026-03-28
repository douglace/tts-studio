use crate::engine::Engine;
use crate::types::{AudioData, AudioFormat, Gender, SynthRequest, Voice};
use anyhow::{Context, Result};
use async_trait::async_trait;
use msedge_tts::tts::client::connect_async;
use msedge_tts::tts::SpeechConfig;
use msedge_tts::voice::get_voices_list_async;

pub struct EdgeTtsEngine;

impl EdgeTtsEngine {
    pub fn new() -> Self {
        Self
    }

    fn map_gender(gender_str: &str) -> Gender {
        match gender_str {
            "Male" => Gender::Male,
            "Female" => Gender::Female,
            _ => Gender::Neutral,
        }
    }

    fn build_speech_config(request: &SynthRequest) -> SpeechConfig {
        // rate: deviation from 1.0 speed as a percentage
        // e.g. speed=1.5 => rate=+50, speed=0.8 => rate=-20
        let rate = ((request.speed - 1.0) * 100.0) as i32;
        // pitch: Hz deviation (request.pitch is already in Hz delta)
        let pitch = request.pitch as i32;
        // volume: 0-100 percentage
        let volume = (request.volume * 100.0) as i32;

        SpeechConfig {
            voice_name: request.voice.id.clone(),
            audio_format: "audio-24khz-96kbitrate-mono-mp3".to_string(),
            pitch,
            rate,
            volume,
        }
    }
}

#[async_trait]
impl Engine for EdgeTtsEngine {
    fn name(&self) -> &str {
        "edge-tts"
    }

    fn requires_network(&self) -> bool {
        true
    }

    async fn list_voices(&self, lang: Option<&str>) -> Result<Vec<Voice>> {
        let ms_voices = get_voices_list_async()
            .await
            .context("Failed to fetch Edge-TTS voices list")?;

        let voices: Vec<Voice> = ms_voices
            .iter()
            .filter(|v| {
                if let Some(l) = lang {
                    v.locale
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .starts_with(&l.to_lowercase())
                } else {
                    true
                }
            })
            .map(|v| {
                let id = v
                    .short_name
                    .clone()
                    .unwrap_or_else(|| v.name.clone());
                let name = id
                    .split('-')
                    .last()
                    .unwrap_or(&id)
                    .replace("Neural", "")
                    .to_string();
                let lang = v.locale.clone().unwrap_or_default();
                let gender = Self::map_gender(v.gender.as_deref().unwrap_or(""));
                Voice {
                    id,
                    name,
                    lang,
                    gender,
                    engine: "edge-tts".to_string(),
                }
            })
            .collect();

        Ok(voices)
    }

    async fn synthesize(&self, request: &SynthRequest) -> Result<AudioData> {
        request.validate()?;

        let mut tts = connect_async()
            .await
            .context("Failed to connect to Edge-TTS")?;

        let config = Self::build_speech_config(request);

        let audio = tts
            .synthesize(&request.text, &config)
            .await
            .context("Edge-TTS synthesis failed")?;

        Ok(AudioData {
            bytes: audio.audio_bytes,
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

    fn make_voice(id: &str, lang: &str, gender: Gender) -> Voice {
        Voice {
            id: id.to_string(),
            name: id.split('-').last().unwrap_or(id).replace("Neural", ""),
            lang: lang.to_string(),
            gender,
            engine: "edge-tts".to_string(),
        }
    }

    #[test]
    fn test_build_speech_config_defaults() {
        let request = SynthRequest {
            text: "Bonjour".to_string(),
            voice: make_voice("fr-FR-HenriNeural", "fr-FR", Gender::Male),
            speed: 1.0,
            pitch: 0.0,
            volume: 1.0,
            output_format: AudioFormat::Mp3,
        };
        let config = EdgeTtsEngine::build_speech_config(&request);
        assert_eq!(config.voice_name, "fr-FR-HenriNeural");
        assert_eq!(config.rate, 0);
        assert_eq!(config.pitch, 0);
        assert_eq!(config.volume, 100);
    }

    #[test]
    fn test_build_speech_config_custom_params() {
        let request = SynthRequest {
            text: "Fast".to_string(),
            voice: make_voice("en-US-AriaNeural", "en-US", Gender::Female),
            speed: 1.5,
            pitch: 10.0,
            volume: 0.8,
            output_format: AudioFormat::Mp3,
        };
        let config = EdgeTtsEngine::build_speech_config(&request);
        assert_eq!(config.rate, 50);
        assert_eq!(config.pitch, 10);
        assert_eq!(config.volume, 80);
    }

    #[test]
    fn test_map_gender() {
        assert_eq!(EdgeTtsEngine::map_gender("Male"), Gender::Male);
        assert_eq!(EdgeTtsEngine::map_gender("Female"), Gender::Female);
        assert_eq!(EdgeTtsEngine::map_gender("Unknown"), Gender::Neutral);
    }
}
