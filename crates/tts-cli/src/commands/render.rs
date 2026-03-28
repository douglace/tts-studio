use std::path::PathBuf;
use colored::*;
use tts_core::audio::format_from_path;
use tts_core::config::Config;
use tts_core::engine::EngineRegistry;
use tts_core::script_parser::{load_character_config, parse_script};
use tts_core::script_renderer::render_script;
use tts_core::types::AudioFormat;

pub async fn run(
    registry: &EngineRegistry,
    config: &Config,
    script_path: Option<String>,
    text: Option<String>,
    characters_path: Option<String>,
    output: Option<String>,
    format: Option<String>,
    default_pause: f32,
    list_characters: bool,
) -> anyhow::Result<()> {
    // Get the script text
    let script_text = match (script_path, text) {
        (Some(path), _) => std::fs::read_to_string(&path)
            .map_err(|e| anyhow::anyhow!("Failed to read script '{}': {}", path, e))?,
        (_, Some(t)) => t,
        _ => anyhow::bail!("Provide --script or --text"),
    };

    // Load character config if provided
    let char_config = match characters_path {
        Some(path) => Some(load_character_config(&PathBuf::from(path))?),
        None => None,
    };

    // Parse the script
    let mut script = parse_script(&script_text, char_config.as_ref(), &config.default_voice)?;
    script.default_pause = default_pause;

    // List characters mode
    if list_characters {
        println!("{}", "Characters found in script:".bold());
        for ch in &script.characters {
            let source = if char_config.is_some()
                && char_config.as_ref().unwrap().characters.iter().any(|e| e.name.to_lowercase() == ch.name.to_lowercase())
            {
                "(from config)".dimmed()
            } else {
                "(default voice)".yellow()
            };
            println!("  {:<15} → {} {}", ch.name.cyan(), ch.voice.id, source);
        }
        return Ok(());
    }

    // Determine output path and format
    let output_format = format
        .as_deref()
        .and_then(AudioFormat::from_extension)
        .unwrap_or(config.default_format);

    let output_path = match output {
        Some(o) => PathBuf::from(o),
        None => {
            config.ensure_output_dir()?;
            config.output_dir.join(format!(
                "script_{}.{}",
                chrono::Utc::now().format("%Y%m%d_%H%M%S"),
                output_format.extension()
            ))
        }
    };

    let target_format = format_from_path(&output_path, output_format);

    // Print script info
    println!("{}", "Script info:".bold());
    println!("  Characters: {}", script.characters.len());
    println!("  Lines: {}", script.line_count());
    println!("  Default pause: {}s", script.default_pause);
    println!("  Output: {}", output_path.display());
    println!();

    // Get the engine (use the first character's engine, or default)
    let engine_name = script.characters.first()
        .map(|c| c.voice.engine.as_str())
        .unwrap_or(&config.default_engine);
    let engine = registry.get(engine_name)
        .ok_or_else(|| anyhow::anyhow!("Engine '{}' not found", engine_name))?;

    // Render
    println!("{}", "Rendering...".bold());
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();

    // Spawn a task to print progress events
    let progress_handle = tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            match event {
                tts_core::script_renderer::RenderEvent::Progress(current, total) => {
                    print!("\r  [{}/{}] ", current + 1, total);
                }
                tts_core::script_renderer::RenderEvent::LineDone(character, preview) => {
                    println!("{}: {}...", character.cyan(), preview.dimmed());
                }
                tts_core::script_renderer::RenderEvent::Done => {
                    println!();
                }
            }
        }
    });

    let audio = render_script(&script, engine, Some(tx)).await?;

    // Wait for progress printer to finish
    let _ = progress_handle.await;

    // Export
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    audio.export(target_format, &output_path)?;
    println!("{} {}", "Done:".green().bold(), output_path.display());

    Ok(())
}
