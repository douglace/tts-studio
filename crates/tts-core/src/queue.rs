use crate::config::Config;
use crate::engine::Engine;
use crate::types::SynthRequest;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum JobStatus {
    Pending,
    Processing,
    Completed,
    Failed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: Uuid,
    pub request: SynthRequest,
    pub output_path: PathBuf,
    pub status: JobStatus,
    pub created_at: DateTime<Utc>,
    pub progress: f32,
}

impl Job {
    pub fn new(request: SynthRequest, output_path: PathBuf) -> Self {
        Self {
            id: Uuid::new_v4(),
            request,
            output_path,
            status: JobStatus::Pending,
            created_at: Utc::now(),
            progress: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QueueState {
    pub jobs: Vec<Job>,
}

impl QueueState {
    fn queue_path() -> PathBuf {
        Config::config_dir().join("queue.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::queue_path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)?;
        let state: QueueState = serde_json::from_str(&content)?;
        Ok(state)
    }

    pub fn save(&self) -> Result<()> {
        let dir = Config::config_dir();
        std::fs::create_dir_all(&dir)?;
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(Self::queue_path(), content)?;
        Ok(())
    }

    pub fn add_job(&mut self, job: Job) {
        self.jobs.push(job);
    }

    pub fn pending_jobs(&self) -> Vec<&Job> {
        self.jobs.iter().filter(|j| j.status == JobStatus::Pending).collect()
    }

    pub fn update_status(&mut self, id: Uuid, status: JobStatus) {
        if let Some(job) = self.jobs.iter_mut().find(|j| j.id == id) {
            job.status = status;
        }
    }

    pub fn update_progress(&mut self, id: Uuid, progress: f32) {
        if let Some(job) = self.jobs.iter_mut().find(|j| j.id == id) {
            job.progress = progress;
        }
    }

    pub fn clear_completed(&mut self) {
        self.jobs.retain(|j| j.status != JobStatus::Completed && !matches!(j.status, JobStatus::Failed(_)));
    }
}

#[derive(Debug, Clone)]
pub enum QueueEvent {
    JobStarted(Uuid),
    JobProgress(Uuid, f32),
    JobCompleted(Uuid, PathBuf),
    JobFailed(Uuid, String),
}

pub async fn process_queue(
    state: Arc<Mutex<QueueState>>,
    engine: Arc<dyn Engine>,
    event_tx: mpsc::UnboundedSender<QueueEvent>,
    max_concurrent: usize,
) {
    let semaphore = Arc::new(tokio::sync::Semaphore::new(max_concurrent));

    loop {
        let job = {
            let mut q = state.lock().await;
            let next = q.jobs.iter().find(|j| j.status == JobStatus::Pending).cloned();
            if let Some(ref j) = next {
                q.update_status(j.id, JobStatus::Processing);
                let _ = q.save();
            }
            next
        };

        let Some(job) = job else {
            break;
        };

        let permit = semaphore.clone().acquire_owned().await.unwrap();
        let engine = engine.clone();
        let state = state.clone();
        let tx = event_tx.clone();

        tokio::spawn(async move {
            let _ = tx.send(QueueEvent::JobStarted(job.id));

            match engine.synthesize(&job.request).await {
                Ok(audio) => {
                    let _ = tx.send(QueueEvent::JobProgress(job.id, 0.8));

                    if let Some(parent) = job.output_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }

                    match audio.export(job.request.output_format, &job.output_path) {
                        Ok(()) => {
                            let mut q = state.lock().await;
                            q.update_status(job.id, JobStatus::Completed);
                            q.update_progress(job.id, 1.0);
                            let _ = q.save();
                            let _ = tx.send(QueueEvent::JobCompleted(job.id, job.output_path.clone()));
                        }
                        Err(e) => {
                            let msg = format!("Export failed: {}", e);
                            let mut q = state.lock().await;
                            q.update_status(job.id, JobStatus::Failed(msg.clone()));
                            let _ = q.save();
                            let _ = tx.send(QueueEvent::JobFailed(job.id, msg));
                        }
                    }
                }
                Err(e) => {
                    let msg = format!("Synthesis failed: {}", e);
                    let mut q = state.lock().await;
                    q.update_status(job.id, JobStatus::Failed(msg.clone()));
                    let _ = q.save();
                    let _ = tx.send(QueueEvent::JobFailed(job.id, msg));
                }
            }

            drop(permit);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{AudioFormat, Gender, Voice};

    fn make_job() -> Job {
        Job::new(
            SynthRequest {
                text: "Test".to_string(),
                voice: Voice {
                    id: "test".to_string(),
                    name: "Test".to_string(),
                    lang: "en-US".to_string(),
                    gender: Gender::Male,
                    engine: "mock".to_string(),
                },
                speed: 1.0,
                pitch: 0.0,
                volume: 1.0,
                output_format: AudioFormat::Mp3,
            },
            PathBuf::from("/tmp/test.mp3"),
        )
    }

    #[test]
    fn test_job_created_as_pending() {
        let job = make_job();
        assert_eq!(job.status, JobStatus::Pending);
        assert_eq!(job.progress, 0.0);
    }

    #[test]
    fn test_queue_add_and_list_pending() {
        let mut q = QueueState::default();
        q.add_job(make_job());
        q.add_job(make_job());
        assert_eq!(q.pending_jobs().len(), 2);
    }

    #[test]
    fn test_queue_update_status() {
        let mut q = QueueState::default();
        let job = make_job();
        let id = job.id;
        q.add_job(job);
        q.update_status(id, JobStatus::Processing);
        assert_eq!(q.pending_jobs().len(), 0);
        assert_eq!(q.jobs[0].status, JobStatus::Processing);
    }

    #[test]
    fn test_queue_clear_completed() {
        let mut q = QueueState::default();
        let job1 = make_job();
        let job2 = make_job();
        let id1 = job1.id;
        q.add_job(job1);
        q.add_job(job2);
        q.update_status(id1, JobStatus::Completed);
        q.clear_completed();
        assert_eq!(q.jobs.len(), 1);
    }

    #[test]
    fn test_queue_serialization_roundtrip() {
        let mut q = QueueState::default();
        q.add_job(make_job());
        let json = serde_json::to_string(&q).unwrap();
        let parsed: QueueState = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.jobs.len(), 1);
    }
}
