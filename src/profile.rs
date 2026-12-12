use crate::{
    ClosedTabEntry, NamedSession, Preferences, SessionState, SitePermission,
    DEFAULT_SEARCH_PROVIDER,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
    pub added_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visited_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PersistentData {
    pub session: SessionState,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(default = "default_search_provider")]
    pub search_provider: String,
    #[serde(default)]
    pub preferences: Preferences,
    #[serde(default)]
    pub recently_closed: Vec<ClosedTabEntry>,
    #[serde(default)]
    pub named_sessions: Vec<NamedSession>,
    #[serde(default)]
    pub site_permissions: Vec<SitePermission>,
}

fn default_search_provider() -> String {
    DEFAULT_SEARCH_PROVIDER.to_string()
}

impl PersistentData {
    pub fn from_session(session: SessionState) -> Self {
        Self {
            session,
            bookmarks: Vec::new(),
            history: Vec::new(),
            search_provider: default_search_provider(),
            preferences: Preferences::default(),
            recently_closed: Vec::new(),
            named_sessions: Vec::new(),
            site_permissions: Vec::new(),
        }
    }
}
pub fn encode_data(data: &PersistentData) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(data)
}

pub fn decode_data(input: &str) -> Result<PersistentData, serde_json::Error> {
    let mut data: PersistentData = serde_json::from_str(input)?;
    data.session.normalize_ids();
    if data.search_provider.trim().is_empty() {
        data.search_provider = default_search_provider();
    }
    Ok(data)
}

pub fn save_data_atomic(path: &std::path::Path, data: &PersistentData) -> std::io::Result<()> {
    let body = encode_data(data).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, body)?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod preference_tests {
    use super::*;

    #[test]
    fn new_profiles_use_system_theme() {
        assert_eq!(Preferences::default().theme, "system");
    }

    #[test]
    fn older_profiles_keep_defaults_for_new_appearance_fields() {
        let old = r#"{"session":{"active":0,"tabs":[],"next_id":1},"bookmarks":[],"history":[],"search_provider":"https://duckduckgo.com/?q={query}","preferences":{"default_zoom":1.0,"site_zoom":{}}}"#;
        let data = decode_data(old).expect("legacy profile should migrate");
        assert_eq!(data.preferences.theme, "system");
        assert_eq!(data.preferences.layout, "vertical");
        assert_eq!(data.preferences.density, "comfortable");
        assert_eq!(data.preferences.text_size, "default");
        assert_eq!(data.preferences.sidebar_width, 240);
        assert!(!data.preferences.address_hover);
        assert!(!data.preferences.minimal_chrome);
        assert!(!data.preferences.transparency);
        assert_eq!(data.preferences.corner_radius, 10);
        assert!(data.preferences.corner_top_left);
        assert!(data.preferences.corner_top_right);
        assert!(!data.preferences.corner_bottom_left);
        assert!(!data.preferences.corner_bottom_right);
        assert!(data.preferences.restore_tabs);
        assert_eq!(data.preferences.home_wallpaper, "");
        assert_eq!(data.preferences.home_favorites_mode, "hover");
        assert_eq!(data.preferences.home_history_mode, "hover");
        assert!(data.preferences.home_show_favorites);
        assert!(data.preferences.home_show_history);
    }

    #[test]
    fn appearance_preferences_survive_profile_round_trip() {
        let mut data = PersistentData::from_session(SessionState::new("about:blank"));
        data.preferences.theme = "light".into();
        data.preferences.accent = "#22C55E".into();
        data.preferences.sidebar_side = "right".into();
        data.preferences.sidebar_collapsed = true;
        data.preferences.sidebar_hover = true;
        data.preferences.sidebar_width = 312;
        data.preferences.address_hover = true;
        data.preferences.minimal_chrome = true;
        data.preferences.transparency = true;
        data.preferences.density = "compact".into();
        data.preferences.text_size = "large".into();
        data.preferences.corner_radius = 16;
        data.preferences.corner_top_left = false;
        data.preferences.corner_bottom_right = true;
        data.preferences.restore_tabs = false;
        data.preferences.home_wallpaper = "preset:nordic-mist.jpg".into();
        data.preferences.home_favorites_mode = "always".into();
        data.preferences.home_history_mode = "off".into();
        data.preferences.home_show_favorites = false;
        data.preferences.home_show_history = false;

        let saved = encode_data(&data).expect("serialize profile");
        let restored = decode_data(&saved).expect("restore profile");
        assert_eq!(restored.preferences.theme, "light");
        assert_eq!(restored.preferences.accent, "#22C55E");
        assert_eq!(restored.preferences.sidebar_side, "right");
        assert!(restored.preferences.sidebar_collapsed);
        assert!(restored.preferences.sidebar_hover);
        assert_eq!(restored.preferences.sidebar_width, 312);
        assert!(restored.preferences.address_hover);
        assert!(restored.preferences.minimal_chrome);
        assert!(restored.preferences.transparency);
        assert_eq!(restored.preferences.density, "compact");
        assert_eq!(restored.preferences.text_size, "large");
        assert_eq!(restored.preferences.corner_radius, 16);
        assert!(!restored.preferences.corner_top_left);
        assert!(restored.preferences.corner_top_right);
        assert!(!restored.preferences.corner_bottom_left);
        assert!(restored.preferences.corner_bottom_right);
        assert!(!restored.preferences.restore_tabs);
        assert_eq!(
            restored.preferences.home_wallpaper,
            "preset:nordic-mist.jpg"
        );
        assert_eq!(restored.preferences.home_favorites_mode, "always");
        assert_eq!(restored.preferences.home_history_mode, "off");
        assert!(!restored.preferences.home_show_favorites);
        assert!(!restored.preferences.home_show_history);
    }
}
