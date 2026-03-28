use tts_core::EngineRegistry;

pub async fn run(registry: &EngineRegistry, voice_id: &str, text: &str) -> anyhow::Result<()> {
    let voices = registry.all_voices(None).await?;
    let voice = voices
        .into_iter()
        .find(|v| v.id == voice_id)
        .ok_or_else(|| anyhow::anyhow!("Voice '{}' not found", voice_id))?;

    let engine = registry
        .get(&voice.engine)
        .ok_or_else(|| anyhow::anyhow!("Engine '{}' not found", voice.engine))?;

    println!("Generating preview with voice '{}'...", voice_id);
    let audio = engine.preview(&voice, text).await?;

    println!("Playing audio...");
    tts_core::playback::play_audio(&audio)?;

    Ok(())
}
