use colored::*;
use tts_core::EngineRegistry;

pub async fn run(
    registry: &EngineRegistry,
    lang: Option<&str>,
    engine_filter: Option<&str>,
) -> anyhow::Result<()> {
    let voices = match engine_filter {
        Some(name) => {
            let engine = registry
                .get(name)
                .ok_or_else(|| anyhow::anyhow!("Engine '{}' not found", name))?;
            engine.list_voices(lang).await?
        }
        None => registry.all_voices(lang).await?,
    };

    if voices.is_empty() {
        println!("{}", "No voices found.".yellow());
        return Ok(());
    }

    println!(
        "{:<35} {:<15} {:<8} {}",
        "ID".bold(),
        "LANG".bold(),
        "GENDER".bold(),
        "ENGINE".bold()
    );
    println!("{}", "-".repeat(70));

    for voice in &voices {
        let gender = format!("{:?}", voice.gender);
        println!(
            "{:<35} {:<15} {:<8} {}",
            voice.id.cyan(),
            voice.lang,
            gender,
            voice.engine.dimmed()
        );
    }

    println!("\n{} voice(s) found.", voices.len().to_string().green());
    Ok(())
}
