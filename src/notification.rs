use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub enum Level {
    Info,
    Warning,
    Error,
}

#[derive(Debug)]
pub struct Notification {
    pub message: String,
    pub level: Level,
    pub created_at: Instant,
    pub duration: Duration,
}

impl Notification {
    pub fn new(message: impl Into<String>, level: Level) -> Self {
        Self {
            message: message.into(),
            level,
            created_at: Instant::now(),
            duration: Duration::from_secs(2),
        }
    }

    pub fn expired(&self) -> bool {
        self.created_at.elapsed() >= self.duration
    }
}
