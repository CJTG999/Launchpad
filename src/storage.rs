use crate::model::AppConfig;

#[cfg(not(target_arch = "wasm32"))]
pub fn load_config() -> AppConfig {
    let Some(path) = config_path() else {
        return AppConfig::default();
    };
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_config(config: &AppConfig) -> Result<(), String> {
    let path = config_path().ok_or("Could not locate the app data directory")?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn config_path() -> Option<std::path::PathBuf> {
    dirs::data_local_dir().map(|path| path.join("Launchpad").join("config.json"))
}

#[cfg(target_arch = "wasm32")]
pub fn load_config() -> AppConfig {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item("launchpad-config").ok().flatten())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
pub fn save_config(config: &AppConfig) -> Result<(), String> {
    let text = serde_json::to_string(config).map_err(|e| e.to_string())?;
    let storage = web_sys::window()
        .ok_or("Browser window is unavailable")?
        .local_storage()
        .map_err(|_| "Browser storage is unavailable")?
        .ok_or("Browser storage is unavailable")?;
    storage
        .set_item("launchpad-config", &text)
        .map_err(|_| "Could not save browser settings".to_string())
}
