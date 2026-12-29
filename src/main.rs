mod errors {
    #[path = "config_error.rs"]
    pub mod config_error;
}

#[path = "config/data.rs"]
mod config_data;

#[path = "config/config.rs"]
mod config;

use config::{Config, APP_NAME};

// loads config and prints it
fn main() {
    let cfg = match Config::load() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("[{APP_NAME}] {err}");
            std::process::exit(1);
        }
    };

    println!(
        "{} | user: {} | model: {:?}",
        cfg.data.app, cfg.user, cfg.data.model
    );
}