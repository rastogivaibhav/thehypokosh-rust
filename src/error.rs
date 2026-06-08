use thiserror::Error;

pub type Result<T> = std::result::Result<T, KoshError>;

#[derive(Debug, Error)]
pub enum KoshError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("missing fact: {0}")]
    MissingFact(String),
    #[error("invalid event: {0}")]
    InvalidEvent(String),
    #[error("reasoning error: {0}")]
    Reasoning(String),
}
