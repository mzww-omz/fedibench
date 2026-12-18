use serde::{Deserialize, Serialize};
use std::{io, path::PathBuf};
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub dark: bool,
    pub menu_width: f32,
    pub widget_width: f32,
    pub menu_visible: bool,
    pub widgets_visible: bool,
    pub context_open: bool,
    pub connections_open: bool,
    pub filters_open: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            dark: false,
            menu_width: 220.,
            widget_width: 280.,
            menu_visible: true,
            widgets_visible: true,
            context_open: true,
            connections_open: true,
            filters_open: true,
        }
    }
}
impl Preferences {
    fn path() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home).join("Library/Application Support/Fedibench/preferences.json")
        })
    }
    pub fn load() -> Self {
        let mut p: Self = Self::path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        p.menu_width = p.menu_width.clamp(168., 340.);
        p.widget_width = p.widget_width.clamp(220., 380.);
        p
    }
    pub fn save(&self) -> io::Result<()> {
        let path = Self::path().ok_or_else(|| io::Error::other("No home directory"))?;
        std::fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec(self)?)?;
        std::fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn older_preferences_receive_defaults() {
        let p: Preferences = serde_json::from_str(r#"{"dark":true}"#).unwrap();
        assert!(p.dark);
        assert!(p.menu_visible && p.widgets_visible);
        assert_eq!(p.menu_width, 220.0);
        let restored: Preferences =
            serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        assert!(restored.dark);
    }
}
