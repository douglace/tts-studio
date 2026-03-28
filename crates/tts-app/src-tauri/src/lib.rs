use std::path::PathBuf;
use tauri::State;
use tokio::sync::Mutex;
use tts_core::config::Config;
use tts_core::engine::edge_tts::EdgeTtsEngine;
use tts_core::engine::EngineRegistry;
use tts_core::types::{AudioFormat, SynthRequest};
use tts_core::queue::{QueueState, Job, JobStatus};

struct AppState {
    registry: EngineRegistry,
    config: Mutex<Config>,
    queue: Mutex<QueueState>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct CharacterDto {
    name: String,
    voice_id: String,
    speed: f32,
    pitch: f32,
    volume: f32,
    default_style: Option<String>,
}

#[derive(serde::Serialize)]
struct ParsedScriptDto {
    characters: Vec<String>,
    elements: Vec<serde_json::Value>,
    line_count: usize,
}

#[derive(serde::Serialize)]
struct VoiceDto {
    id: String,
    name: String,
    lang: String,
    gender: String,
    engine: String,
}

impl From<tts_core::types::Voice> for VoiceDto {
    fn from(v: tts_core::types::Voice) -> Self {
        Self {
            id: v.id,
            name: v.name,
            lang: v.lang,
            gender: format!("{:?}", v.gender),
            engine: v.engine,
        }
    }
}

#[derive(serde::Serialize)]
struct JobDto {
    id: String,
    status: String,
    progress: f32,
    output_path: String,
    text_preview: String,
    voice_id: String,
    created_at: String,
}

impl From<&Job> for JobDto {
    fn from(j: &Job) -> Self {
        let status = match &j.status {
            JobStatus::Pending => "pending".to_string(),
            JobStatus::Processing => "processing".to_string(),
            JobStatus::Completed => "completed".to_string(),
            JobStatus::Failed(e) => format!("failed: {}", e),
        };
        Self {
            id: j.id.to_string(),
            status,
            progress: j.progress,
            output_path: j.output_path.display().to_string(),
            text_preview: j.request.text.chars().take(80).collect(),
            voice_id: j.request.voice.id.clone(),
            created_at: j.created_at.to_rfc3339(),
        }
    }
}

#[tauri::command]
async fn list_voices(
    state: State<'_, AppState>,
    lang: Option<String>,
) -> Result<Vec<VoiceDto>, String> {
    state
        .registry
        .all_voices(lang.as_deref())
        .await
        .map(|voices| voices.into_iter().map(VoiceDto::from).collect())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_engines(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    Ok(state
        .registry
        .list()
        .into_iter()
        .map(String::from)
        .collect())
}

#[tauri::command]
async fn preview_voice(
    state: State<'_, AppState>,
    voice_id: String,
    text: String,
) -> Result<(), String> {
    let voices = state
        .registry
        .all_voices(None)
        .await
        .map_err(|e| e.to_string())?;
    let voice = voices
        .into_iter()
        .find(|v| v.id == voice_id)
        .ok_or_else(|| format!("Voice '{}' not found", voice_id))?;
    let engine = state
        .registry
        .get(&voice.engine)
        .ok_or_else(|| format!("Engine '{}' not found", voice.engine))?;
    let audio = engine
        .preview(&voice, &text)
        .await
        .map_err(|e| e.to_string())?;
    tts_core::playback::play_audio_async(audio).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn generate_audio(
    state: State<'_, AppState>,
    voice_id: String,
    text: String,
    speed: f32,
    pitch: f32,
    volume: f32,
    format: String,
    output_path: Option<String>,
) -> Result<String, String> {
    let voices = state
        .registry
        .all_voices(None)
        .await
        .map_err(|e| e.to_string())?;
    let voice = voices
        .into_iter()
        .find(|v| v.id == voice_id)
        .ok_or_else(|| format!("Voice '{}' not found", voice_id))?;
    let engine = state
        .registry
        .get(&voice.engine)
        .ok_or_else(|| format!("Engine '{}' not found", voice.engine))?;

    let output_format = AudioFormat::from_extension(&format).unwrap_or(AudioFormat::Mp3);
    let config = state.config.lock().await;

    let path = match output_path {
        Some(p) => PathBuf::from(p),
        None => {
            config
                .ensure_output_dir()
                .map_err(|e| e.to_string())?;
            config.output_dir.join(format!(
                "{}.{}",
                chrono::Utc::now().format("%Y%m%d_%H%M%S"),
                output_format.extension()
            ))
        }
    };

    let request = SynthRequest {
        text,
        voice,
        speed,
        pitch,
        volume,
        output_format,
    };

    let audio = engine
        .synthesize(&request)
        .await
        .map_err(|e| e.to_string())?;
    audio
        .export(output_format, &path)
        .map_err(|e| e.to_string())?;

    Ok(path.display().to_string())
}

#[tauri::command]
async fn get_queue(state: State<'_, AppState>) -> Result<Vec<JobDto>, String> {
    let q = state.queue.lock().await;
    Ok(q.jobs.iter().map(JobDto::from).collect())
}

#[tauri::command]
async fn clear_queue(state: State<'_, AppState>) -> Result<usize, String> {
    let mut q = state.queue.lock().await;
    let before = q.jobs.len();
    q.clear_completed();
    q.save().map_err(|e| e.to_string())?;
    Ok(before - q.jobs.len())
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let config = state.config.lock().await;
    serde_json::to_value(&*config).map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_config(state: State<'_, AppState>, config_json: String) -> Result<(), String> {
    let new_config: Config =
        serde_json::from_str(&config_json).map_err(|e| e.to_string())?;
    new_config.save().map_err(|e| e.to_string())?;
    let mut config = state.config.lock().await;
    *config = new_config;
    Ok(())
}

#[tauri::command]
async fn parse_script(text: String, state: State<'_, AppState>) -> Result<ParsedScriptDto, String> {
    let config = state.config.lock().await;
    let script = tts_core::script_parser::parse_script(&text, None, &config.default_voice)
        .map_err(|e| e.to_string())?;

    Ok(ParsedScriptDto {
        characters: script.character_names(),
        elements: script.elements.iter().map(|e| serde_json::to_value(e).unwrap_or_default()).collect(),
        line_count: script.line_count(),
    })
}

#[tauri::command]
async fn render_script_audio(
    state: State<'_, AppState>,
    text: String,
    characters: Vec<CharacterDto>,
    default_pause: f32,
    format: String,
) -> Result<String, String> {
    let config = state.config.lock().await;

    // Parse the script
    let mut script = tts_core::script_parser::parse_script(&text, None, &config.default_voice)
        .map_err(|e| e.to_string())?;
    script.default_pause = default_pause;

    // Override characters with the provided DTOs (voice mappings from the UI)
    for dto in &characters {
        if let Some(ch) = script.characters.iter_mut().find(|c| c.name.to_lowercase() == dto.name.to_lowercase()) {
            // Find the actual voice from the registry
            let voices = state.registry.all_voices(None).await.map_err(|e| e.to_string())?;
            if let Some(voice) = voices.into_iter().find(|v| v.id == dto.voice_id) {
                ch.voice = voice;
            }
            ch.speed = dto.speed;
            ch.pitch = dto.pitch;
            ch.volume = dto.volume;
            ch.default_style = dto.default_style.clone();
        }
    }

    // Get engine
    let engine_name = script.characters.first()
        .map(|c| c.voice.engine.as_str())
        .unwrap_or(&config.default_engine);
    let engine = state.registry.get(engine_name)
        .ok_or_else(|| format!("Engine '{}' not found", engine_name))?;

    // Render
    let audio = tts_core::script_renderer::render_script(&script, engine, None).await
        .map_err(|e| e.to_string())?;

    // Export
    let output_format = tts_core::types::AudioFormat::from_extension(&format)
        .unwrap_or(tts_core::types::AudioFormat::Mp3);

    config.ensure_output_dir().map_err(|e| e.to_string())?;
    let path = config.output_dir.join(format!(
        "script_{}.{}",
        chrono::Utc::now().format("%Y%m%d_%H%M%S"),
        output_format.extension()
    ));

    audio.export(output_format, &path).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

#[tauri::command]
async fn preview_script_line(
    state: State<'_, AppState>,
    text: String,
    voice_id: String,
    speed: f32,
    pitch: f32,
    volume: f32,
) -> Result<(), String> {
    let voices = state.registry.all_voices(None).await.map_err(|e| e.to_string())?;
    let voice = voices.into_iter().find(|v| v.id == voice_id)
        .ok_or_else(|| format!("Voice '{}' not found", voice_id))?;
    let engine = state.registry.get(&voice.engine)
        .ok_or_else(|| format!("Engine '{}' not found", voice.engine))?;

    let request = tts_core::types::SynthRequest {
        text,
        voice,
        speed,
        pitch,
        volume,
        output_format: tts_core::types::AudioFormat::Mp3,
    };

    let audio = engine.synthesize(&request).await.map_err(|e| e.to_string())?;
    tts_core::playback::play_audio_async(audio).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut registry = EngineRegistry::new();
    registry.register(Box::new(EdgeTtsEngine::new()));

    let config = Config::load().unwrap_or_default();

    // After edge-tts registration
    if let Some(ref api_key) = config.fish_api_key {
        registry.register(Box::new(tts_core::engine::fish_speech::FishSpeechEngine::new(api_key.clone())));
    }
    if let Some(ref endpoint) = config.kokoro_endpoint {
        registry.register(Box::new(tts_core::engine::kokoro::KokoroEngine::new(endpoint.clone())));
    }
    if let Some(ref api_key) = config.google_tts_api_key {
        registry.register(Box::new(tts_core::engine::google_tts::GoogleTtsEngine::new(api_key.clone())));
    }
    let queue = QueueState::load().unwrap_or_default();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            registry,
            config: Mutex::new(config),
            queue: Mutex::new(queue),
        })
        .invoke_handler(tauri::generate_handler![
            list_voices,
            list_engines,
            preview_voice,
            generate_audio,
            get_queue,
            clear_queue,
            get_config,
            save_config,
            parse_script,
            render_script_audio,
            preview_script_line,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
