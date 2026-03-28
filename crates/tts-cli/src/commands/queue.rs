use colored::*;
use tts_core::QueueState;

pub fn list() -> anyhow::Result<()> {
    let state = QueueState::load()?;

    if state.jobs.is_empty() {
        println!("{}", "Queue is empty.".dimmed());
        return Ok(());
    }

    println!(
        "{:<38} {:<12} {:<8} {}",
        "ID".bold(),
        "STATUS".bold(),
        "PROGRESS".bold(),
        "OUTPUT".bold()
    );
    println!("{}", "-".repeat(80));

    for job in &state.jobs {
        let status = match &job.status {
            tts_core::JobStatus::Pending => "Pending".yellow(),
            tts_core::JobStatus::Processing => "Running".blue(),
            tts_core::JobStatus::Completed => "Done".green(),
            tts_core::JobStatus::Failed(e) => format!("Failed: {}", e).red(),
        };
        let progress = format!("{:.0}%", job.progress * 100.0);
        println!(
            "{:<38} {:<12} {:<8} {}",
            job.id.to_string().dimmed(),
            status,
            progress,
            job.output_path.display()
        );
    }

    Ok(())
}

pub fn clear() -> anyhow::Result<()> {
    let mut state = QueueState::load()?;
    let before = state.jobs.len();
    state.clear_completed();
    state.save()?;
    let removed = before - state.jobs.len();
    println!("Cleared {} job(s).", removed);
    Ok(())
}
