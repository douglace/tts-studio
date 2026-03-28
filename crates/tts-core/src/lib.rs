pub mod audio;
pub mod config;
pub mod engine;
pub mod playback;
pub mod text;
pub mod types;

pub use types::*;
pub use config::Config;
pub use engine::{Engine, EngineRegistry};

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
