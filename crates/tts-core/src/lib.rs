pub mod audio;
pub mod config;
pub mod engine;
pub mod playback;
pub mod queue;
pub mod script;
pub mod script_parser;
pub mod script_renderer;
pub mod text;
pub mod types;

pub use types::*;
pub use config::Config;
pub use engine::{Engine, EngineRegistry};
pub use queue::{Job, JobStatus, QueueState, QueueEvent};
pub use script::{Script, Character, ScriptLine, ScriptElement, CharacterConfig};

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert_eq!(version(), "0.1.0");
    }
}
