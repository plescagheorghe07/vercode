use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum ConfigError {
    MissingUser,
    MissingHomeDir,
    InvalidDir,
    Invalid(&'static str),
    Io { path: PathBuf, message: String },
    Json { path: PathBuf, message: String },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingUser => write!(f, "Cannot determine execution user."),
            Self::MissingHomeDir => write!(f, "Cannot determine home directory."),
            Self::InvalidDir => write!(f, "Config directory path is not set."),
            Self::Invalid(reason) => write!(f, "Invalid config: {reason}."),
            Self::Json { path, message } => {
                write!(f, "Invalid JSON in {}: {message}", path.display())
            }
            Self::Io { path, message } => {
                write!(f, "I/O error on {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for ConfigError {}
