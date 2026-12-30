use crate::{InstanceProfile, LauncherError};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherConfig {
    pub theme: String,
    pub selected_instance: String,
    pub instances: Vec<InstanceProfile>,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            theme: "dark-futuristic".into(),
            selected_instance: "Vanilla 1.21.11".into(),
            instances: vec![InstanceProfile::default()],
        }
    }
}

pub struct ConfigStore;

impl ConfigStore {
    pub fn load(path: impl AsRef<Path>) -> Result<LauncherConfig, LauncherError> {
        let path = path.as_ref();

        if !path.exists() {
            return Ok(LauncherConfig::default());
        }

        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn save(
        path: impl AsRef<Path>,
        config: &LauncherConfig,
    ) -> Result<(), LauncherError> {
        let path = path.as_ref();

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let raw = serde_json::to_string_pretty(config)?;
        fs::write(path, raw)?;

        Ok(())
    }
}