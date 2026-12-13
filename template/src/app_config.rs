use super::app_data;
use serde::{Deserialize, Serialize};

fn default_zoom_factor() -> f64 {
    1.0
}

fn default_true() -> bool {
    true
}

// $HOME/.config/web2app_apps/app_name/config.json
#[derive(Serialize, Deserialize, Debug)]
pub struct AppConfig {
    #[serde(default = "default_zoom_factor")]
    pub zoom_factor: f64,

    #[serde(default)]
    pub dark_reader_enabled: bool,

    #[serde(default = "default_true")]
    pub is_notification_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            zoom_factor: default_zoom_factor(),
            dark_reader_enabled: false,
            is_notification_enabled: default_true(),
        }
    }
}

impl AppConfig {
    fn config_dir() -> std::path::PathBuf {
        home::home_dir()
            .expect("failed to resolve home directory")
            .join(".config")
            .join(app_data::APPS_DIR)
            .join(app_data::APP_NAME)
    }

    fn config_path() -> std::path::PathBuf {
        Self::config_dir().join("config.json")
    }

    fn create_config_dir() {
        let config_dir = Self::config_dir();

        if !config_dir.exists() {
            std::fs::create_dir_all(config_dir).expect("failed to create config directory");
        }
    }

    pub fn load() -> Self {
        let config_path = Self::config_path();

        if !config_path.exists() {
            Self::create_config_dir();
            return Self::default();
        }

        let Ok(config_file) = std::fs::File::open(&config_path) else {
            return Self::default();
        };

        let mut config: Self = serde_json::from_reader(config_file).unwrap_or_default();
        if !config.zoom_factor.is_finite() || config.zoom_factor <= 0.0 {
            config.zoom_factor = default_zoom_factor();
        }
        config
    }

    pub fn save(&self) {
        Self::create_config_dir();
        let config_path = Self::config_path();

        if let Ok(config_file) = std::fs::File::create(config_path) {
            let _ = serde_json::to_writer_pretty(config_file, self);
        }
    }

    pub fn dark_reader_text(&self) -> &'static str {
        if self.dark_reader_enabled {
            "Disable DarkReader"
        } else {
            "Enable DarkReader"
        }
    }
}
