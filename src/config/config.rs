use std::fs;
use std::path::{Path, PathBuf};

use crate::config_data::ConfigData;
use crate::errors::config_error::ConfigError;

pub const APP_NAME: &str = "VerCode";
pub const SHORT_APP_NAME: &str = "vercode";
pub const CONFIG_FILE_NAME: &str = "config.json";

#[derive(Debug)]
#[allow(dead_code)]
pub struct Config {
    pub user: String,
    pub dir: PathBuf,
    pub data: ConfigData,
}

#[allow(dead_code)] // save and config_file_path are not used yet
impl Config {
    // loads config, creates it if missing
    pub fn load() -> Result<Self, ConfigError> {
        let user = Self::resolve_user()?;
        let dir = Self::resolve_config_dir()?;

        Self::ensure_directory(&dir)?;

        let config_path = dir.join(CONFIG_FILE_NAME);
        let data = if config_path.exists() {
            Self::read_config_file(&config_path, &user)?
        } else {
            let default_data = ConfigData::default_for_user(user.clone());
            default_data.validate()?;
            Self::write_config_file_atomic(&config_path, &default_data)?;
            default_data
        };

        let config = Self { user, dir, data };
        config.data.validate()?;

        Ok(config)
    }

    // path to config.json
    pub fn config_file_path(&self) -> PathBuf {
        self.dir.join(CONFIG_FILE_NAME)
    }

    // checks and saves config
    pub fn save(&self) -> Result<(), ConfigError> {
        self.data.validate()?;
        Self::write_config_file_atomic(&self.config_file_path(), &self.data)
    }

    // windows -> USERNAME, linux/mac -> USER
    fn resolve_user() -> Result<String, ConfigError> {
        std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .map_err(|_| ConfigError::MissingUser)
    }

    // reads main directory: home/.vercode
    fn resolve_config_dir() -> Result<PathBuf, ConfigError> {
        let home = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .ok_or(ConfigError::MissingHomeDir)?;

        Ok(home.join(format!(".{SHORT_APP_NAME}")))
    }

    // creates the directory if missing
    fn ensure_directory(dir: &Path) -> Result<(), ConfigError> {
        if dir.as_os_str().is_empty() {
            return Err(ConfigError::InvalidDir);
        }

        fs::create_dir_all(dir).map_err(|e| ConfigError::Io {
            path: dir.to_path_buf(),
            message: e.to_string(),
        })
    }

    // reads config.json
    fn read_config_file(path: &Path, fallback_user: &str) -> Result<ConfigData, ConfigError> {
        let raw = fs::read_to_string(path).map_err(|e| ConfigError::Io {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;

        // some windows editors add a bom, remove it
        let raw = raw.trim_start_matches('\u{feff}');

        let to_json_error = |e: serde_json::Error| ConfigError::Json {
            path: path.to_path_buf(),
            message: e.to_string(),
        };

        let mut data: ConfigData = serde_json::from_str(raw).map_err(to_json_error)?;

        if data.user.is_empty() {
            data.user = fallback_user.to_string();
        }

        // missing fields got default values, write them to the file too
        let json: serde_json::Value = serde_json::from_str(raw).map_err(to_json_error)?;
        let full = serde_json::to_value(&data).map_err(to_json_error)?;
        let has_missing = full
            .as_object()
            .is_some_and(|fields| fields.keys().any(|key| json.get(key).is_none()));

        if has_missing {
            data.validate()?;
            Self::write_config_file_atomic(path, &data)?;
        }

        Ok(data)
    }

    // writes a temp file, then renames it
    fn write_config_file_atomic(path: &Path, data: &ConfigData) -> Result<(), ConfigError> {
        let tmp_path = path.with_extension("json.tmp");
        let content = data.to_json_pretty().map_err(|e| ConfigError::Json {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;

        fs::write(&tmp_path, content).map_err(|e| ConfigError::Io {
            path: tmp_path.clone(),
            message: e.to_string(),
        })?;

        fs::rename(&tmp_path, path).map_err(|e| ConfigError::Io {
            path: path.to_path_buf(),
            message: e.to_string(),
        })
    }
}