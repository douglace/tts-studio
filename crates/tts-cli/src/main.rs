mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "tts", about = "TTS Studio — Outil de synthèse vocale local")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Lister les voix disponibles
    Voices {
        #[arg(short, long)]
        lang: Option<String>,
        #[arg(short, long)]
        engine: Option<String>,
    },
    /// Écouter un aperçu d'une voix
    Preview {
        #[arg(short, long)]
        voice: String,
        #[arg(short, long, default_value = "Bonjour, ceci est un test de synthèse vocale.")]
        text: String,
    },
    /// Générer un audio à partir de texte
    Generate {
        #[arg(short, long)]
        text: Option<String>,
        #[arg(short, long)]
        file: Vec<String>,
        #[arg(short, long)]
        voice: Option<String>,
        #[arg(short, long)]
        output: Option<String>,
        #[arg(long, default_value_t = 1.0)]
        speed: f32,
        #[arg(long, default_value_t = 0.0)]
        pitch: f32,
        #[arg(long, default_value_t = 1.0)]
        volume: f32,
        #[arg(long)]
        format: Option<String>,
        #[arg(long)]
        engine: Option<String>,
    },
    /// Gérer la file d'attente
    Queue {
        #[command(subcommand)]
        action: QueueAction,
    },
    /// Lister les moteurs installés
    Engines,
    /// Générer un audio multi-voix à partir d'un script
    Render {
        /// Fichier script (.txt)
        #[arg(short, long)]
        script: Option<String>,
        /// Texte balisé inline
        #[arg(short, long)]
        text: Option<String>,
        /// Fichier de personnages (.toml)
        #[arg(short, long)]
        characters: Option<String>,
        /// Fichier de sortie
        #[arg(short, long)]
        output: Option<String>,
        /// Format de sortie
        #[arg(long)]
        format: Option<String>,
        /// Pause par défaut entre répliques (secondes)
        #[arg(long, default_value_t = 0.5)]
        default_pause: f32,
        /// Lister les personnages détectés sans générer
        #[arg(long)]
        list_characters: bool,
    },
}

#[derive(Subcommand)]
enum QueueAction {
    /// Lister les jobs
    List,
    /// Supprimer les jobs terminés/échoués
    Clear,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let mut registry = tts_core::EngineRegistry::new();
    registry.register(Box::new(tts_core::engine::edge_tts::EdgeTtsEngine::new()));

    let config = tts_core::Config::load()?;

    // After the edge-tts registration
    if let Some(ref api_key) = config.fish_api_key {
        registry.register(Box::new(tts_core::engine::fish_speech::FishSpeechEngine::new(api_key.clone())));
    }
    if let Some(ref endpoint) = config.kokoro_endpoint {
        registry.register(Box::new(tts_core::engine::kokoro::KokoroEngine::new(endpoint.clone())));
    }
    if let Some(ref api_key) = config.google_tts_api_key {
        registry.register(Box::new(tts_core::engine::google_tts::GoogleTtsEngine::new(api_key.clone())));
    }

    match cli.command {
        Commands::Voices { lang, engine } => {
            commands::voices::run(&registry, lang.as_deref(), engine.as_deref()).await?;
        }
        Commands::Preview { voice, text } => {
            commands::preview::run(&registry, &voice, &text).await?;
        }
        Commands::Generate {
            text, file, voice, output, speed, pitch, volume, format, engine,
        } => {
            commands::generate::run(
                &registry, &config, text, file, voice, output, speed, pitch, volume, format, engine,
            )
            .await?;
        }
        Commands::Queue { action } => match action {
            QueueAction::List => commands::queue::list()?,
            QueueAction::Clear => commands::queue::clear()?,
        },
        Commands::Engines => {
            commands::engines::run(&registry);
        }
        Commands::Render {
            script, text, characters, output, format, default_pause, list_characters,
        } => {
            commands::render::run(
                &registry, &config, script, text, characters, output, format, default_pause, list_characters,
            ).await?;
        }
    }

    Ok(())
}
