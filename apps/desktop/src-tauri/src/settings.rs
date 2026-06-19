use serde::{Deserialize, Serialize};

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub default_view: String,
    pub follow_symlinks: bool,
    pub include_hidden: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            default_view: "list".into(),
            follow_symlinks: false,
            include_hidden: true,
        }
    }
}
