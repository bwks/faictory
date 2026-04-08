use thiserror::Error;

#[derive(Debug, Error)]
pub enum FaictoryError {
    #[error("config error: {0}")]
    Config(String),

    #[error("sherpa error: {0}")]
    Sherpa(String),

    #[error("nats error: {0}")]
    Nats(String),

    #[error("git error: {0}")]
    Git(String),

    #[error("backend error: {0}")]
    Backend(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
