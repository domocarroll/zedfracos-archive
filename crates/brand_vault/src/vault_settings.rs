use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct BrandVaultSettings {
    pub paths: Vec<PathBuf>,
    pub index_on_startup: bool,
    pub watch_for_changes: bool,
}

impl Default for BrandVaultSettings {
    fn default() -> Self {
        let mut paths = Vec::new();
        if let Some(home) = dirs::home_dir() {
            paths.push(home.join("Documents/subfrac.os"));
        }

        Self {
            paths,
            index_on_startup: true,
            watch_for_changes: true,
        }
    }
}

impl BrandVaultSettings {
    pub fn register(_cx: &mut gpui::App) {
        // Placeholder for future settings registration
    }
}
