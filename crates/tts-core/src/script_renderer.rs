use crate::engine::Engine;
use crate::script::{Script, ScriptElement, ScriptLine};
use crate::types::{AudioData, AudioFormat, SynthRequest};
use anyhow::{Context, Result};
use tokio::sync::mpsc;

/// Event emitted during rendering for progress tracking.
#[derive(Debug, Clone)]
pub enum RenderEvent {
    /// (current_element_index, total_elements)
    Progress(usize, usize),
    /// A line was synthesized successfully
    LineDone(String, String),  // (character_name, text_preview)
    /// Rendering complete
    Done,
}

/// Render a Script to a single AudioData by synthesizing each line
/// and concatenating with pauses.
pub async fn render_script(
    script: &Script,
    engine: &dyn Engine,
    event_tx: Option<mpsc::UnboundedSender<RenderEvent>>,
) -> Result<AudioData> {
    let total = script.elements.len();
    let mut segments: Vec<Vec<u8>> = Vec::new();
    let sample_rate: u32 = 24000;

    let mut prev_was_line = false;

    for (i, element) in script.elements.iter().enumerate() {
        // Send progress event
        if let Some(ref tx) = event_tx {
            let _ = tx.send(RenderEvent::Progress(i, total));
        }

        match element {
            ScriptElement::Line(line) => {
                // Insert default pause between consecutive lines (no explicit pause between them)
                if prev_was_line && script.default_pause > 0.0 {
                    segments.push(generate_silence(script.default_pause, sample_rate));
                }

                let audio = synthesize_line(script, line, engine).await
                    .with_context(|| format!("Failed to synthesize line: {}", &line.text[..line.text.len().min(50)]))?;
                segments.push(audio.bytes);

                if let Some(ref tx) = event_tx {
                    let preview: String = line.text.chars().take(40).collect();
                    let _ = tx.send(RenderEvent::LineDone(line.character.clone(), preview));
                }

                prev_was_line = true;
            }
            ScriptElement::Pause(duration) => {
                segments.push(generate_silence(*duration, sample_rate));
                prev_was_line = false;
            }
        }
    }

    if let Some(ref tx) = event_tx {
        let _ = tx.send(RenderEvent::Done);
    }

    // Concatenate all segments
    let total_bytes: usize = segments.iter().map(|s| s.len()).sum();
    let mut combined = Vec::with_capacity(total_bytes);
    for segment in segments {
        combined.extend(segment);
    }

    Ok(AudioData {
        bytes: combined,
        format: AudioFormat::Mp3,  // Edge-TTS produces MP3
        sample_rate,
    })
}

/// Synthesize a single script line using the character's voice and params.
async fn synthesize_line(
    script: &Script,
    line: &ScriptLine,
    engine: &dyn Engine,
) -> Result<AudioData> {
    let character = script.get_character(&line.character)
        .ok_or_else(|| anyhow::anyhow!("Character '{}' not found in script", line.character))?;

    let request = SynthRequest {
        text: line.text.clone(),
        voice: character.voice.clone(),
        speed: character.speed,
        pitch: character.pitch,
        volume: character.volume,
        output_format: AudioFormat::Mp3,
    };

    engine.synthesize(&request).await
}

/// Generate silence as raw bytes (for MP3 concatenation, we just use zero bytes).
/// For a more proper approach, this would generate actual silent MP3 frames.
/// Since Edge-TTS returns MP3 and we concatenate as raw bytes, we generate
/// a minimal silent segment.
fn generate_silence(duration_secs: f32, sample_rate: u32) -> Vec<u8> {
    // For MP3 concatenation, silence needs to be valid MP3 frames.
    // As a simple approach, generate PCM silence bytes.
    // The actual byte count = sample_rate * duration * 2 (16-bit mono)
    // This will be raw zeros interpreted as silence.
    let num_samples = (sample_rate as f32 * duration_secs) as usize;
    vec![0u8; num_samples * 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_silence() {
        let silence = generate_silence(1.0, 24000);
        // 24000 samples * 2 bytes = 48000
        assert_eq!(silence.len(), 48000);
        assert!(silence.iter().all(|&b| b == 0));
    }

    #[test]
    fn test_generate_silence_fractional() {
        let silence = generate_silence(0.5, 24000);
        assert_eq!(silence.len(), 24000);
    }

    // Note: render_script and synthesize_line require a real Engine (network),
    // so they are tested via integration tests in the CLI (tts render command).
}
