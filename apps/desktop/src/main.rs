use launcher_core::{ConfigStore, LauncherConfig};

fn main() {
    let config_path = "beyond-launcher.json";

    let config = ConfigStore::load(config_path)
        .unwrap_or_else(|_| LauncherConfig::default());

    println!("Beyond Launcher");
    println!("Theme: {}", config.theme);
    println!("Selected: {}", config.selected_instance);
}