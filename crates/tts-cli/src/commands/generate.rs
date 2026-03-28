use std::path::PathBuf;
use tts_core::audio::format_from_path;
use tts_core::types::{AudioFormat, SynthRequest};
use tts_core::{Config, EngineRegistry};

pub async fn run(
    registry: &EngineRegistry,
    config: &Config,
    text: Option<String>,
    files: Vec<String>,
    voice_id: Option<String>,
    output: Option<String>,
    speed: f32,
    pitch: f32,
    volume: f32,
    format: Option<String>,
    engine_name: Option<String>,
) -> anyhow::Result<()> {
    let voice_id = voice_id.unwrap_or_else(|| config.default_voice.clone());

    let voices = registry.all_voices(None).await?;
    let voice = voices
        .into_iter()
        .find(|v| v.id == voice_id)
        .ok_or_else(|| anyhow::anyhow!("Voice '{}' not found", voice_id))?;

    let engine_name = engine_name.unwrap_or_else(|| voice.engine.clone());
    let engine = registry
        .get(&engine_name)
        .ok_or_else(|| anyhow::anyhow!("Engine '{}' not found", engine_name))?;

    let mut texts = Vec::new();
    if let Some(t) = text {
        texts.push(("input".to_string(), t));
    }
    for f in &files {
        let content = std::fs::read_to_string(f)
            .map_err(|e| anyhow::anyhow!("Failed to read '{}': {}", f, e))?;
        let name = PathBuf::from(f)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "output".to_string());
        texts.push((name, content));
    }

    if texts.is_empty() {
        anyhow::bail!("Provide --text or --file");
    }

    let output_format = format
        .as_deref()
        .and_then(AudioFormat::from_extension)
        .unwrap_or(config.default_format);

    config.ensure_output_dir()?;

    for (name, content) in &texts {
        let output_path = match &output {
            Some(o) => {
                let p = PathBuf::from(o);
                if p.is_dir() || texts.len() > 1 {
                    std::fs::create_dir_all(&p)?;
                    p.join(format!("{}.{}", name, output_format.extension()))
                } else {
                    p.clone()
                }
            }
            None => config
                .output_dir
                .join(format!("{}.{}", name, output_format.extension())),
        };

        let target_format = format_from_path(&output_path, output_format);

        let request = SynthRequest {
            text: content.clone(),
            voice: voice.clone(),
            speed,
            pitch,
            volume,
            output_format: target_format,
        };

        println!("Generating: {} -> {}", name, output_path.display());
        let audio = engine.synthesize(&request).await?;
        audio.export(target_format, &output_path)?;
        println!("Done: {}", output_path.display());
    }

    Ok(())
}
