use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Source {
    #[serde(rename = "type")]
    pub source_type: String,
    pub path: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub sources: Vec<Source>,
}

pub fn expand_tilde(path: &str) -> PathBuf {
    if path.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(&path[2..]);
        }
    }
    PathBuf::from(path)
}

pub fn load_config() -> Config {
    let config_path = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("~/.local/share"))
        .join("glider")
        .join("sources.json");

    if !config_path.exists() {
        eprintln!("Warning: config file not found at {:?}, using empty sources", config_path);
        return Config { sources: vec![] };
    }

    match std::fs::read_to_string(&config_path) {
        Ok(content) => match serde_json::from_str(&content) {
            Ok(config) => config,
            Err(e) => {
                eprintln!("Warning: failed to parse config file: {}", e);
                Config { sources: vec![] }
            }
        },
        Err(e) => {
            eprintln!("Warning: failed to read config file: {}", e);
            Config { sources: vec![] }
        }
    }
}
