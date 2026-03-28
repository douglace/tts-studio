use colored::*;
use tts_core::EngineRegistry;

pub fn run(registry: &EngineRegistry) {
    let engines = registry.list();
    println!("{}", "Installed engines:".bold());
    for name in engines {
        println!("  - {}", name.cyan());
    }
}
