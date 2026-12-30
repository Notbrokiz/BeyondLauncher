pub mod config;
pub mod launch;
pub mod models;

pub use config::{ConfigStore, LauncherConfig};
pub use launch::{build_launch_plan, LaunchPlan};
pub use models::{GameVersion, InstanceProfile, LoaderKind};

#[derive(Debug, thiserror::Error)]
pub enum LauncherError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}