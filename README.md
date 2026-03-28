# TTS Studio

Application locale de synthèse vocale (Text-to-Speech) en Rust avec interface CLI et GUI desktop.

**4 moteurs TTS** | **Multi-voix** (narrateur + personnages) | **CLI + GUI** | **Gratuit**

![Rust](https://img.shields.io/badge/Rust-2021-orange)
![Tauri](https://img.shields.io/badge/Tauri-v2-blue)
![React](https://img.shields.io/badge/React-19-cyan)
![License](https://img.shields.io/badge/license-MIT-green)

---

## Fonctionnalités

- **4 moteurs TTS** interchangeables via architecture plugin
- **Multi-voix** : créez des dialogues avec plusieurs personnages, chacun avec sa propre voix
- **CLI complète** : automatisation, scripting, intégration CI/CD
- **GUI desktop** (Tauri + React) : interface graphique avec preview, file d'attente, explorateur de voix
- **VoicePicker** : sélection de voix avec recherche, filtres par langue/moteur, preview inline
- **Export** : MP3, WAV, OGG, FLAC
- **File d'attente** : batch processing avec jobs en arrière-plan
- **Configuration** : TOML persistant (~/.tts-studio/config.toml)

## Moteurs disponibles

| Moteur | Qualité | Prix | Offline | Voice Cloning |
|--------|---------|------|---------|---------------|
| **Edge-TTS** | Bonne | Gratuit illimité | Non | Non |
| **Kokoro** | Excellente (#1 TTS Arena) | Gratuit illimité | Oui | Non |
| **Fish Speech** | Excellente | 10k chars/mois gratuit | Non | Oui |
| **Google Cloud TTS** | Studio/WaveNet/Neural2 | 1M chars/mois gratuit | Non | Non |

## Installation

### Prérequis

- [Rust](https://rustup.rs/) (edition 2021)
- [Node.js](https://nodejs.org/) + [pnpm](https://pnpm.io/)
- [Docker](https://www.docker.com/) (optionnel, pour Kokoro)

### Build

```bash
git clone https://github.com/douglace/tts-studio.git
cd tts-studio

# Build CLI
cargo build --release -p tts-cli

# Build GUI
cd crates/tts-app
pnpm install
pnpm tauri build
```

Le binaire CLI est à `target/release/tts`, l'app GUI à `crates/tts-app/src-tauri/target/release/`.

## Utilisation — CLI

### Lister les voix

```bash
# Toutes les voix
tts voices

# Filtrer par langue
tts voices --lang fr

# Filtrer par moteur
tts voices --engine kokoro
```

### Générer un audio

```bash
# Voix par défaut
tts generate --text "Bonjour le monde" -o bonjour.mp3

# Choisir une voix et un moteur
tts generate --engine google-tts --voice fr-FR-Studio-D --text "Texte ici" -o output.mp3

# Depuis un fichier
tts generate --voice af_heart --file article.txt -o narration.mp3

# Réglages audio
tts generate --voice fr-FR-HenriNeural --text "Test" --speed 0.8 --pitch -10 --volume 0.9 -o test.wav
```

### Prévisualiser une voix

```bash
tts preview --voice fr-FR-Studio-D --text "Ceci est un test"
```

### Multi-voix (dialogues)

Créez un fichier `dialogue.txt` :

```
[Narrateur] Il était une fois un roi très puissant.
[Roi, style=angry] Je veux plus de pouvoir !
[pause 1.5s]
[Serviteur, style=fearful] Oui... votre majesté.
[Narrateur] Le serviteur tremblait de peur.
```

Optionnel — créez un fichier `roles.toml` pour mapper les personnages aux voix :

```toml
default_pause = 0.5

[[characters]]
name = "Narrateur"
voice = "fr-FR-Studio-D"
speed = 0.9
pitch = -5.0
volume = 1.0

[[characters]]
name = "Roi"
voice = "fr-FR-Neural2-G"
speed = 0.8
pitch = -20.0
volume = 1.0
default_style = "angry"

[[characters]]
name = "Serviteur"
voice = "fr-FR-Wavenet-F"
speed = 1.2
pitch = 10.0
volume = 0.9
```

Générez l'audio :

```bash
# Sans mapping (voix par défaut pour tous)
tts render --script dialogue.txt -o output.mp3

# Avec mapping de voix
tts render --script dialogue.txt --characters roles.toml -o output.mp3

# Lister les personnages détectés
tts render --script dialogue.txt --list-characters
```

### Format de balisage

| Syntaxe | Description |
|---------|-------------|
| `[Nom]` | Réplique attribuée au personnage "Nom" |
| `[Nom, style=angry]` | Réplique avec style/émotion |
| `[pause 1.5s]` | Silence de 1.5 secondes |
| Texte sans balise | Continuation du dernier personnage |

### Gérer la file d'attente

```bash
tts queue list    # Voir les jobs
tts queue clear   # Supprimer les terminés
```

### Lister les moteurs

```bash
tts engines
```

## Utilisation — GUI

```bash
cd crates/tts-app
pnpm tauri dev
```

L'application desktop contient 6 pages :

| Page | Description |
|------|-------------|
| **Generate** | Génération mono-voix avec VoicePicker, sliders, preview |
| **Script** | Éditeur multi-voix en mode texte balisé |
| **Scènes** | Éditeur multi-voix visuel (style Linear) avec blocs par réplique |
| **Queue** | File d'attente avec barres de progression |
| **Voices** | Explorateur de toutes les voix avec filtres et preview |
| **Settings** | Configuration, clés API, dossier de sortie |

## Configuration des moteurs

### Edge-TTS (actif par défaut)

Aucune configuration requise. Nécessite internet.

### Kokoro (local, gratuit, illimité)

```bash
# Lancer le serveur Docker (une seule fois)
docker run -d --name kokoro-tts -p 8880:8880 ghcr.io/remsky/kokoro-fastapi-cpu:latest
```

Dans `~/.tts-studio/config.toml` :

```toml
kokoro_endpoint = "http://localhost:8880"
```

### Fish Speech (cloud, voice cloning)

1. Créez un compte sur [fish.audio](https://fish.audio/)
2. Copiez votre clé API

```toml
fish_api_key = "votre-clé-ici"
```

### Google Cloud TTS (WaveNet, Studio)

1. Activez l'API Text-to-Speech dans [Google Cloud Console](https://console.cloud.google.com/)
2. Créez une clé API

```toml
google_tts_api_key = "votre-clé-ici"
```

## Architecture

```
tts-studio/
├── Cargo.toml                    # Workspace
├── crates/
│   ├── tts-core/                 # Lib — moteurs, audio, queue, config, scripts
│   │   └── src/
│   │       ├── engine/
│   │       │   ├── mod.rs        # Engine trait + EngineRegistry
│   │       │   ├── edge_tts.rs   # Microsoft Edge TTS
│   │       │   ├── kokoro.rs     # Kokoro (local)
│   │       │   ├── fish_speech.rs# Fish Audio (cloud)
│   │       │   └── google_tts.rs # Google Cloud TTS
│   │       ├── types.rs          # Voice, SynthRequest, AudioData
│   │       ├── audio.rs          # Export MP3/WAV/OGG/FLAC
│   │       ├── playback.rs       # Lecture audio (rodio)
│   │       ├── queue.rs          # File d'attente async
│   │       ├── config.rs         # Configuration TOML
│   │       ├── text.rs           # Découpage de texte
│   │       ├── script.rs         # Types multi-voix
│   │       ├── script_parser.rs  # Parser [Personnage] balisé
│   │       └── script_renderer.rs# Génération audio multi-voix
│   │
│   ├── tts-cli/                  # Binaire CLI
│   │   └── src/
│   │       ├── main.rs           # Clap commands
│   │       └── commands/         # voices, preview, generate, render, queue, engines
│   │
│   └── tts-app/                  # App Tauri + React
│       ├── src-tauri/            # Backend Rust (Tauri commands)
│       └── src/                  # Frontend React + Tailwind
│           ├── pages/            # Generate, Script, Scenes, Queue, Voices, Settings
│           └── components/       # VoicePicker
```

### Ajouter un nouveau moteur

Implémentez le trait `Engine` :

```rust
#[async_trait]
pub trait Engine: Send + Sync {
    fn name(&self) -> &str;
    fn requires_network(&self) -> bool;
    async fn list_voices(&self, lang: Option<&str>) -> Result<Vec<Voice>>;
    async fn synthesize(&self, request: &SynthRequest) -> Result<AudioData>;
    async fn preview(&self, voice: &Voice, sample_text: &str) -> Result<AudioData>;
}
```

Puis enregistrez-le dans `EngineRegistry` dans `main.rs` et `lib.rs` (Tauri).

## Tests

```bash
cargo test -p tts-core    # 57 tests unitaires
cargo test                # Tous les tests
```

## Licence

MIT
