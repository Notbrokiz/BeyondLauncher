use crate::InstanceProfile;

#[derive(Debug, Clone)]
pub struct LaunchPlan {
    pub java_executable: String,
    pub arguments: Vec<String>,
    pub working_directory: String,
}

pub fn build_launch_plan(profile: &InstanceProfile) -> LaunchPlan {
    let java = profile
        .java_path
        .clone()
        .unwrap_or_else(|| "java".into());

    LaunchPlan {
        java_executable: java,
        arguments: vec![
            format!("-Xms{}M", profile.min_memory_mb),
            format!("-Xmx{}M", profile.max_memory_mb),
            "-Dfile.encoding=UTF-8".into(),
            "<minecraft-jvm-and-game-arguments-not-yet-resolved>".into(),
        ],
        working_directory: profile.game_dir.clone(),
    }
}