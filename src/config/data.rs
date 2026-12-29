use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config::APP_NAME;
use crate::errors::config_error::ConfigError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigData {
    pub app: String,
    pub user: String,
    pub model: String,
    pub max_tokens: u32,
    pub workspace_root: Option<PathBuf>,
    // unknown fields from the file, kept on rewrite
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ConfigData {
    // default config for this user
    pub fn default_for_user(user: impl Into<String>) -> Self {
        Self {
            app: APP_NAME.to_string(),
            user: user.into(),
            model: String::new(),
            max_tokens: 4096,
            workspace_root: None,
            extra: serde_json::Map::new(),
        }
    }

    // checks user and max_tokens
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.user.trim().is_empty() {
            return Err(ConfigError::Invalid("user cannot be empty"));
        }
        if self.max_tokens == 0 {
            return Err(ConfigError::Invalid("max_tokens must be greater than 0"));
        }
        Ok(())
    }

    #[allow(dead_code)] // will be used for the ai model
    pub fn has_model(&self) -> bool {
        !self.model.trim().is_empty()
    }

    // config -> json text
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

// default values for fields missing from config.json
impl Default for ConfigData {
    fn default() -> Self {
        Self::default_for_user("")
    }
}

