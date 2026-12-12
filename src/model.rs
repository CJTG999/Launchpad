use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct AppEntry {
    pub name: String,
    pub target: PathBuf,
    pub arguments: Vec<String>,
    pub source: String,
    pub favorite: bool,
}

impl AppEntry {
    pub fn search_text(&self) -> String {
        format!("{} {} {}", self.name, self.target.display(), self.source).to_lowercase()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomApp {
    pub name: String,
    pub target: PathBuf,
    #[serde(default)]
    pub arguments: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub custom_apps: Vec<CustomApp>,
}

pub fn favorite_key(app: &AppEntry) -> String {
    format!(
        "{}|{}",
        app.name.to_lowercase(),
        app.target.to_string_lossy().to_lowercase()
    )
}
