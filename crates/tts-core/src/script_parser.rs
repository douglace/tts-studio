use crate::script::{CharacterConfig, CharacterEntry, Script, ScriptElement, ScriptLine, Character};
use crate::types::{Gender, Voice};
use anyhow::{Context, Result};
use std::path::Path;

/// Parse tagged text into a Script.
/// If character_config is provided, maps character names to voices/params.
/// Otherwise, all characters get the default_voice.
pub fn parse_script(text: &str, character_config: Option<&CharacterConfig>, default_voice: &str) -> Result<Script> {
    let mut elements = Vec::new();
    let mut found_characters: Vec<String> = Vec::new();
    let mut last_character = "Narrateur".to_string();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        // Check for [pause Xs]
        if let Some(pause) = parse_pause(trimmed) {
            elements.push(ScriptElement::Pause(pause));
            continue;
        }

        // Check for [Character] or [Character, style=xxx]
        if let Some((name, style, rest)) = parse_tag(trimmed) {
            last_character = name.clone();
            if !found_characters.iter().any(|c| c.to_lowercase() == name.to_lowercase()) {
                found_characters.push(name.clone());
            }
            if !rest.is_empty() {
                elements.push(ScriptElement::Line(ScriptLine {
                    character: name,
                    text: rest,
                    style,
                }));
            }
        } else {
            // No tag — continuation of last character
            if !found_characters.iter().any(|c| c.to_lowercase() == last_character.to_lowercase()) {
                found_characters.push(last_character.clone());
            }
            elements.push(ScriptElement::Line(ScriptLine {
                character: last_character.clone(),
                text: trimmed.to_string(),
                style: None,
            }));
        }
    }

    // Build characters from found names + config
    let mut default_pause = 0.5;
    let characters = found_characters.iter().map(|name| {
        if let Some(config) = character_config {
            if let Some(p) = config.default_pause {
                default_pause = p;
            }
            if let Some(entry) = config.characters.iter().find(|e| e.name.to_lowercase() == name.to_lowercase()) {
                return character_from_entry(entry);
            }
        }
        Character::new(name, make_default_voice(default_voice))
    }).collect();

    Ok(Script {
        characters,
        elements,
        default_pause,
    })
}

/// Parse a [pause Xs] directive. Returns duration in seconds.
fn parse_pause(line: &str) -> Option<f32> {
    let trimmed = line.trim();
    if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
        return None;
    }
    let inner = &trimmed[1..trimmed.len()-1].trim();
    let lower = inner.to_lowercase();
    if !lower.starts_with("pause ") {
        return None;
    }
    let duration_str = lower.strip_prefix("pause ")?.trim();
    let duration_str = duration_str.strip_suffix('s').unwrap_or(duration_str);
    let duration: f32 = duration_str.parse().ok()?;
    if duration > 0.0 && duration <= 30.0 {
        Some(duration)
    } else {
        None
    }
}

/// Parse [Name] or [Name, style=xxx] followed by text.
/// Returns (name, style, remaining_text).
fn parse_tag(line: &str) -> Option<(String, Option<String>, String)> {
    if !line.starts_with('[') {
        return None;
    }
    let close = line.find(']')?;
    let tag_content = &line[1..close];
    let rest = line[close+1..].trim().to_string();

    // Check if this looks like a pause
    if tag_content.trim().to_lowercase().starts_with("pause ") {
        return None;
    }

    // Parse "Name" or "Name, style=xxx"
    let parts: Vec<&str> = tag_content.splitn(2, ',').collect();
    let name = parts[0].trim().to_string();

    if name.is_empty() {
        return None;
    }

    let style = if parts.len() > 1 {
        let attr = parts[1].trim();
        if let Some(val) = attr.strip_prefix("style=") {
            Some(val.trim().to_string())
        } else {
            None
        }
    } else {
        None
    };

    Some((name, style, rest))
}

fn character_from_entry(entry: &CharacterEntry) -> Character {
    Character {
        name: entry.name.clone(),
        voice: Voice {
            id: entry.voice.clone(),
            name: entry.voice.split('-').last().unwrap_or(&entry.voice).replace("Neural", ""),
            lang: entry.voice.split('-').take(2).collect::<Vec<_>>().join("-"),
            gender: Gender::Neutral,
            engine: "edge-tts".to_string(),
        },
        speed: entry.speed.unwrap_or(1.0),
        pitch: entry.pitch.unwrap_or(0.0),
        volume: entry.volume.unwrap_or(1.0),
        default_style: entry.default_style.clone(),
    }
}

fn make_default_voice(voice_id: &str) -> Voice {
    Voice {
        id: voice_id.to_string(),
        name: voice_id.split('-').last().unwrap_or(voice_id).replace("Neural", ""),
        lang: voice_id.split('-').take(2).collect::<Vec<_>>().join("-"),
        gender: Gender::Neutral,
        engine: "edge-tts".to_string(),
    }
}

/// Load a CharacterConfig from a TOML file.
pub fn load_character_config(path: &Path) -> Result<CharacterConfig> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    let config: CharacterConfig = toml::from_str(&content)
        .with_context(|| format!("Failed to parse {}", path.display()))?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_script() {
        let text = "[Narrateur] Il était une fois.\n[Roi] Bonjour !";
        let script = parse_script(text, None, "fr-FR-HenriNeural").unwrap();
        assert_eq!(script.characters.len(), 2);
        assert_eq!(script.line_count(), 2);
    }

    #[test]
    fn test_parse_with_style() {
        let text = "[Roi, style=angry] Je suis furieux !";
        let script = parse_script(text, None, "default").unwrap();
        assert_eq!(script.line_count(), 1);
        if let ScriptElement::Line(line) = &script.elements[0] {
            assert_eq!(line.character, "Roi");
            assert_eq!(line.style, Some("angry".to_string()));
            assert_eq!(line.text, "Je suis furieux !");
        } else {
            panic!("Expected Line");
        }
    }

    #[test]
    fn test_parse_pause() {
        let text = "[Narrateur] Hello.\n[pause 1.5s]\n[Narrateur] World.";
        let script = parse_script(text, None, "default").unwrap();
        assert_eq!(script.elements.len(), 3);
        assert!(matches!(script.elements[1], ScriptElement::Pause(p) if (p - 1.5).abs() < 0.01));
    }

    #[test]
    fn test_parse_continuation_without_tag() {
        let text = "[Narrateur] First line.\nSecond line without tag.";
        let script = parse_script(text, None, "default").unwrap();
        assert_eq!(script.line_count(), 2);
        if let ScriptElement::Line(line) = &script.elements[1] {
            assert_eq!(line.character, "Narrateur");
        } else {
            panic!("Expected Line");
        }
    }

    #[test]
    fn test_parse_default_character_no_tag() {
        let text = "Text without any tag at all.";
        let script = parse_script(text, None, "default").unwrap();
        assert_eq!(script.characters.len(), 1);
        assert_eq!(script.characters[0].name, "Narrateur");
    }

    #[test]
    fn test_parse_empty_lines_skipped() {
        let text = "[A] Hello.\n\n\n[B] World.";
        let script = parse_script(text, None, "default").unwrap();
        assert_eq!(script.line_count(), 2);
    }

    #[test]
    fn test_parse_with_character_config() {
        let config = CharacterConfig {
            default_pause: Some(0.8),
            characters: vec![
                CharacterEntry {
                    name: "Roi".to_string(),
                    voice: "fr-FR-RemyMultilingualNeural".to_string(),
                    speed: Some(0.8),
                    pitch: Some(-20.0),
                    volume: Some(1.0),
                    default_style: Some("angry".to_string()),
                },
            ],
        };
        let text = "[Roi] Bonjour !";
        let script = parse_script(text, Some(&config), "default").unwrap();
        assert_eq!(script.default_pause, 0.8);
        assert_eq!(script.characters[0].voice.id, "fr-FR-RemyMultilingualNeural");
        assert_eq!(script.characters[0].speed, 0.8);
    }

    #[test]
    fn test_parse_pause_helper() {
        assert_eq!(parse_pause("[pause 2s]"), Some(2.0));
        assert_eq!(parse_pause("[pause 0.5s]"), Some(0.5));
        assert_eq!(parse_pause("[pause 1]"), Some(1.0));
        assert_eq!(parse_pause("[pause 0s]"), None);  // must be > 0
        assert_eq!(parse_pause("[pause 50s]"), None);  // must be <= 30
        assert_eq!(parse_pause("[Roi] text"), None);
        assert_eq!(parse_pause("not a tag"), None);
    }

    #[test]
    fn test_parse_tag_helper() {
        let (name, style, rest) = parse_tag("[Roi] Bonjour").unwrap();
        assert_eq!(name, "Roi");
        assert!(style.is_none());
        assert_eq!(rest, "Bonjour");

        let (name, style, _) = parse_tag("[Roi, style=angry] Text").unwrap();
        assert_eq!(name, "Roi");
        assert_eq!(style, Some("angry".to_string()));

        assert!(parse_tag("No tag").is_none());
        assert!(parse_tag("[pause 2s]").is_none());
    }
}
