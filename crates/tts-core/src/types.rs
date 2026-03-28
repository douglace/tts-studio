use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Gender {
    Male,
    Female,
    Neutral,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum AudioFormat {
    Mp3,
    Wav,
    Ogg,
    Flac,
}

impl AudioFormat {
    pub fn extension(&self) -> &str {
        match self {
            AudioFormat::Mp3 => "mp3",
            AudioFormat::Wav => "wav",
            AudioFormat::Ogg => "ogg",
            AudioFormat::Flac => "flac",
        }
    }

    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "mp3" => Some(AudioFormat::Mp3),
            "wav" => Some(AudioFormat::Wav),
            "ogg" => Some(AudioFormat::Ogg),
            "flac" => Some(AudioFormat::Flac),
            _ => None,
        }
    }
}

impl fmt::Display for AudioFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.extension())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voice {
    pub id: String,
    pub name: String,
    pub lang: String,
    pub gender: Gender,
    pub engine: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynthRequest {
    pub text: String,
    pub voice: Voice,
    pub speed: f32,
    pub pitch: f32,
    pub volume: f32,
    pub output_format: AudioFormat,
}

impl SynthRequest {
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.text.trim().is_empty() {
            anyhow::bail!("Text cannot be empty");
        }
        if self.speed < 0.5 || self.speed > 2.0 {
            anyhow::bail!("Speed must be between 0.5 and 2.0");
        }
        if self.pitch < -50.0 || self.pitch > 50.0 {
            anyhow::bail!("Pitch must be between -50 and +50");
        }
        if self.volume < 0.0 || self.volume > 1.0 {
            anyhow::bail!("Volume must be between 0.0 and 1.0");
        }
        Ok(())
    }
}

pub struct AudioData {
    pub bytes: Vec<u8>,
    pub format: AudioFormat,
    pub sample_rate: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_format_extension() {
        assert_eq!(AudioFormat::Mp3.extension(), "mp3");
        assert_eq!(AudioFormat::Wav.extension(), "wav");
        assert_eq!(AudioFormat::Ogg.extension(), "ogg");
        assert_eq!(AudioFormat::Flac.extension(), "flac");
    }

    #[test]
    fn test_audio_format_from_extension() {
        assert_eq!(AudioFormat::from_extension("mp3"), Some(AudioFormat::Mp3));
        assert_eq!(AudioFormat::from_extension("MP3"), Some(AudioFormat::Mp3));
        assert_eq!(AudioFormat::from_extension("xyz"), None);
    }

    #[test]
    fn test_synth_request_validate_ok() {
        let req = SynthRequest {
            text: "Hello".to_string(),
            voice: Voice {
                id: "test".to_string(),
                name: "Test".to_string(),
                lang: "en-US".to_string(),
                gender: Gender::Male,
                engine: "test".to_string(),
            },
            speed: 1.0,
            pitch: 0.0,
            volume: 1.0,
            output_format: AudioFormat::Mp3,
        };
        assert!(req.validate().is_ok());
    }

    #[test]
    fn test_synth_request_validate_empty_text() {
        let req = SynthRequest {
            text: "  ".to_string(),
            voice: Voice {
                id: "test".to_string(),
                name: "Test".to_string(),
                lang: "en-US".to_string(),
                gender: Gender::Male,
                engine: "test".to_string(),
            },
            speed: 1.0,
            pitch: 0.0,
            volume: 1.0,
            output_format: AudioFormat::Mp3,
        };
        assert!(req.validate().is_err());
    }

    #[test]
    fn test_synth_request_validate_speed_out_of_range() {
        let req = SynthRequest {
            text: "Hello".to_string(),
            voice: Voice {
                id: "test".to_string(),
                name: "Test".to_string(),
                lang: "en-US".to_string(),
                gender: Gender::Male,
                engine: "test".to_string(),
            },
            speed: 3.0,
            pitch: 0.0,
            volume: 1.0,
            output_format: AudioFormat::Mp3,
        };
        assert!(req.validate().is_err());
    }

    #[test]
    fn test_voice_serialization_roundtrip() {
        let voice = Voice {
            id: "fr-FR-HenriNeural".to_string(),
            name: "Henri".to_string(),
            lang: "fr-FR".to_string(),
            gender: Gender::Male,
            engine: "edge-tts".to_string(),
        };
        let json = serde_json::to_string(&voice).unwrap();
        let deserialized: Voice = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, "fr-FR-HenriNeural");
        assert_eq!(deserialized.gender, Gender::Male);
    }
}
