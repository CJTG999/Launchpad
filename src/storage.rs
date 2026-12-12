use crate::model::AppConfig;

pub fn load_config() -> AppConfig {
    let Some(path) = config_path() else { return AppConfig::default() };
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_config(config: &AppConfig) -> Result<(), String> {
    let path = config_path().ok_or("Could not locate the app data directory")?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

fn config_path() -> Option<std::path::PathBuf> {
    dirs::data_local_dir().map(|path| path.join("Launchpad").join("config.json"))
}
