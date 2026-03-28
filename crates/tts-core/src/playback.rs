use crate::types::AudioData;
use anyhow::{Context, Result};
use rodio::{Decoder, OutputStream, Sink};
use std::io::Cursor;

/// Play audio data through the default audio output device.
/// Blocks until playback is complete.
pub fn play_audio(data: &AudioData) -> Result<()> {
    let (_stream, stream_handle) =
        OutputStream::try_default().context("Failed to open audio output device")?;

    let sink = Sink::try_new(&stream_handle).context("Failed to create audio sink")?;

    let cursor = Cursor::new(data.bytes.clone());
    let source = Decoder::new(cursor).context("Failed to decode audio for playback")?;

    sink.append(source);
    sink.sleep_until_end();

    Ok(())
}

/// Play audio data in a background thread. Returns immediately.
pub fn play_audio_async(data: AudioData) -> Result<()> {
    std::thread::spawn(move || {
        if let Err(e) = play_audio(&data) {
            eprintln!("Playback error: {}", e);
        }
    });
    Ok(())
}
