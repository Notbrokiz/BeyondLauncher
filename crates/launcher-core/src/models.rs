use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameVersion {
    pub id: String,
    pub version_type: String,
    pub release_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoaderKind {
    Vanilla,
    Fabric,
    Forge,
    NeoForge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceProfile {
    pub name: String,
    pub minecraft_version: String,
    pub loader: LoaderKind,
    pub game_dir: String,
    pub java_path: Option<String>,
    pub min_memory_mb: u32,
    pub max_memory_mb: u32,
}

impl Default for InstanceProfile {
    fn default() -> Self {
        Self {
            name: "Vanilla 1.21.11".into(),
            minecraft_version: "1.21.11".into(),
            loader: LoaderKind::Vanilla,
            game_dir: "instances/vanilla-1.21.11".into(),
            java_path: None,
            min_memory_mb: 512,
            max_memory_mb: 2048,
        }
    }
}