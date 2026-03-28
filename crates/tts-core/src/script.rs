use crate::types::Voice;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    pub voice: Voice,
    pub speed: f32,
    pub pitch: f32,
    pub volume: f32,
    pub default_style: Option<String>,
}

impl Character {
    pub fn new(name: &str, voice: Voice) -> Self {
        Self {
            name: name.to_string(),
            voice,
            speed: 1.0,
            pitch: 0.0,
            volume: 1.0,
            default_style: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptLine {
    pub character: String,
    pub text: String,
    pub style: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScriptElement {
    Line(ScriptLine),
    Pause(f32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Script {
    pub characters: Vec<Character>,
    pub elements: Vec<ScriptElement>,
    pub default_pause: f32,
}

impl Script {
    pub fn new() -> Self {
        Self {
            characters: Vec::new(),
            elements: Vec::new(),
            default_pause: 0.5,
        }
    }

    pub fn get_character(&self, name: &str) -> Option<&Character> {
        self.characters.iter().find(|c| c.name.to_lowercase() == name.to_lowercase())
    }

    pub fn character_names(&self) -> Vec<String> {
        self.characters.iter().map(|c| c.name.clone()).collect()
    }

    pub fn line_count(&self) -> usize {
        self.elements.iter().filter(|e| matches!(e, ScriptElement::Line(_))).count()
    }
}

/// TOML format for importing character configurations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterConfig {
    pub default_pause: Option<f32>,
    pub characters: Vec<CharacterEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterEntry {
    pub name: String,
    pub voice: String,
    pub speed: Option<f32>,
    pub pitch: Option<f32>,
    pub volume: Option<f32>,
    pub default_style: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Gender;

    fn make_voice(id: &str) -> Voice {
        Voice {
            id: id.to_string(),
            name: id.to_string(),
            lang: "fr-FR".to_string(),
            gender: Gender::Male,
            engine: "edge-tts".to_string(),
        }
    }

    #[test]
    fn test_character_new() {
        let ch = Character::new("Narrateur", make_voice("fr-FR-HenriNeural"));
        assert_eq!(ch.name, "Narrateur");
        assert_eq!(ch.speed, 1.0);
        assert_eq!(ch.pitch, 0.0);
        assert_eq!(ch.volume, 1.0);
        assert!(ch.default_style.is_none());
    }

    #[test]
    fn test_script_get_character_case_insensitive() {
        let mut script = Script::new();
        script.characters.push(Character::new("Roi", make_voice("test")));
        assert!(script.get_character("roi").is_some());
        assert!(script.get_character("ROI").is_some());
        assert!(script.get_character("Roi").is_some());
        assert!(script.get_character("unknown").is_none());
    }

    #[test]
    fn test_script_line_count() {
        let mut script = Script::new();
        script.elements.push(ScriptElement::Line(ScriptLine {
            character: "A".to_string(),
            text: "Hello".to_string(),
            style: None,
        }));
        script.elements.push(ScriptElement::Pause(1.0));
        script.elements.push(ScriptElement::Line(ScriptLine {
            character: "B".to_string(),
            text: "World".to_string(),
            style: None,
        }));
        assert_eq!(script.line_count(), 2);
    }

    #[test]
    fn test_character_config_deserialize() {
        let toml_str = r#"
default_pause = 0.5

[[characters]]
name = "Roi"
voice = "fr-FR-HenriNeural"
speed = 0.8
pitch = -20.0
volume = 1.0
default_style = "angry"
"#;
        let config: CharacterConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.default_pause, Some(0.5));
        assert_eq!(config.characters.len(), 1);
        assert_eq!(config.characters[0].name, "Roi");
        assert_eq!(config.characters[0].default_style, Some("angry".to_string()));
    }

    #[test]
    fn test_script_serialization_roundtrip() {
        let mut script = Script::new();
        script.characters.push(Character::new("Test", make_voice("v1")));
        script.elements.push(ScriptElement::Line(ScriptLine {
            character: "Test".to_string(),
            text: "Hello".to_string(),
            style: Some("happy".to_string()),
        }));
        let json = serde_json::to_string(&script).unwrap();
        let parsed: Script = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.characters.len(), 1);
        assert_eq!(parsed.line_count(), 1);
    }
}
