//! Configuration management for sshuttle tunnels.
//!
//! Stores tunnel configs and groups in `~/.config/sshuttle-manager/config.json`.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Configuration for a single sshuttle tunnel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelConfig {
    pub host: String,
    pub subnets: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_args: Option<Vec<String>>,
}

/// All saved configurations.
#[derive(Debug, Default)]
pub struct Config {
    /// Named tunnel configurations.
    pub tunnels: HashMap<String, TunnelConfig>,
    /// Named groups of tunnels (must share same host).
    pub groups: HashMap<String, Vec<String>>,
}

/// Returns base config directory: `~/.config/sshuttle-manager/`
fn config_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config/sshuttle-manager")
}

/// Returns path to config file: `~/.config/sshuttle-manager/config.json`
pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

/// Returns path to PID directory: `~/.config/sshuttle-manager/pids/`
pub fn pid_dir() -> PathBuf {
    config_dir().join("pids")
}

/// Load config from disk. Returns empty config if file doesn't exist.
pub fn load() -> Result<Config> {
    let path = config_path();
    if !path.exists() {
        return Ok(Config::default());
    }

    let content =
        fs::read_to_string(&path).with_context(|| format!("Failed to read {}", path.display()))?;

    let raw: HashMap<String, serde_json::Value> =
        serde_json::from_str(&content).with_context(|| "Failed to parse config JSON")?;

    let mut config = Config::default();

    for (key, value) in raw {
        if key == "_groups" {
            if let Ok(groups) = serde_json::from_value(value) {
                config.groups = groups;
            }
        } else if let Ok(tunnel) = serde_json::from_value(value) {
            config.tunnels.insert(key, tunnel);
        }
    }

    Ok(config)
}

/// Save config to disk.
pub fn save(config: &Config) -> Result<()> {
    fs::create_dir_all(config_dir())?;

    let mut raw: HashMap<String, serde_json::Value> = HashMap::new();

    for (name, tunnel) in &config.tunnels {
        raw.insert(name.clone(), serde_json::to_value(tunnel)?);
    }

    if !config.groups.is_empty() {
        raw.insert("_groups".to_string(), serde_json::to_value(&config.groups)?);
    }

    let content = serde_json::to_string_pretty(&raw)?;
    fs::write(config_path(), content).with_context(|| "Failed to write config")?;

    Ok(())
}
