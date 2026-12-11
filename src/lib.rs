use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DEFAULT_SEARCH_PROVIDER: &str = "https://duckduckgo.com/?q={query}";
pub const HOME_PAGE_URL: &str = "lumen://home";
pub const SETTINGS_PAGE_URL: &str = "lumen://settings";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Preferences {
    #[serde(default = "default_zoom")]
    pub default_zoom: f64,
    #[serde(default)]
    pub site_zoom: BTreeMap<String, f64>,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default = "default_layout")]
    pub layout: String,
    #[serde(default = "default_sidebar_side")]
    pub sidebar_side: String,
    #[serde(default)]
    pub sidebar_collapsed: bool,
    #[serde(default)]
    pub sidebar_hover: bool,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: u16,
    #[serde(default = "default_sidebar_collapsed_width")]
    pub sidebar_collapsed_width: u16,
    #[serde(default)]
    pub address_hover: bool,
    #[serde(default)]
    pub transparency: bool,
    #[serde(default = "default_density")]
    pub density: String,
    #[serde(default = "default_text_size")]
    pub text_size: String,
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default)]
    pub high_contrast: bool,
    #[serde(default)]
    pub strong_focus: bool,
    #[serde(default = "default_gesture_action")]
    pub gesture_left: String,
    #[serde(default = "default_gesture_action")]
    pub gesture_right: String,
    #[serde(default = "default_gesture_action")]
    pub gesture_up: String,
    #[serde(default = "default_gesture_action")]
    pub gesture_down: String,
    #[serde(default)]
    pub downloads_directory: String,
    #[serde(default)]
    pub ask_download_location: bool,
    #[serde(default = "default_shortcut_focus")]
    pub shortcut_focus_address: String,
    #[serde(default = "default_shortcut_palette")]
    pub shortcut_command_palette: String,
    #[serde(default = "default_shortcut_new_tab")]
    pub shortcut_new_tab: String,
    #[serde(default = "default_shortcut_close_tab")]
    pub shortcut_close_tab: String,
    #[serde(default)]
    pub minimal_chrome: bool,
    #[serde(default = "default_corner_radius")]
    pub corner_radius: u16,
    #[serde(default = "default_corner_top_left")]
    pub corner_top_left: bool,
    #[serde(default = "default_corner_top_right")]
    pub corner_top_right: bool,
    #[serde(default)]
    pub corner_bottom_left: bool,
    #[serde(default)]
    pub corner_bottom_right: bool,
    #[serde(default = "default_restore_tabs")]
    pub restore_tabs: bool,
    #[serde(default)]
    pub home_wallpaper: String,
    #[serde(default = "default_home_display")]
    pub home_favorites_mode: String,
    #[serde(default = "default_home_display")]
    pub home_history_mode: String,
    #[serde(default = "default_true")]
    pub home_show_favorites: bool,
    #[serde(default = "default_true")]
    pub home_show_history: bool,
}

fn default_zoom() -> f64 {
    1.0
}

fn default_theme() -> String {
    "system".into()
}
fn default_accent() -> String {
    "#A65A3A".into()
}
fn default_layout() -> String {
    "vertical".into()
}
fn default_sidebar_side() -> String {
    "left".into()
}
fn default_density() -> String {
    "comfortable".into()
}
fn default_text_size() -> String {
    "default".into()
}
fn default_gesture_action() -> String {
    "none".into()
}
fn default_shortcut_focus() -> String { "Ctrl+L".into() }
fn default_shortcut_palette() -> String { "Ctrl+K".into() }
fn default_shortcut_new_tab() -> String { "Ctrl+T".into() }
fn default_shortcut_close_tab() -> String { "Ctrl+W".into() }
fn default_sidebar_width() -> u16 {
    240
}
fn default_sidebar_collapsed_width() -> u16 {
    36
}
fn default_corner_radius() -> u16 {
    10
}
fn default_corner_top_left() -> bool {
    true
}
fn default_corner_top_right() -> bool {
    true
}
fn default_restore_tabs() -> bool {
    true
}
fn default_true() -> bool {
    true
}
fn default_home_display() -> String {
    "hover".into()
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            default_zoom: default_zoom(),
            site_zoom: BTreeMap::new(),
            theme: default_theme(),
            accent: default_accent(),
            layout: default_layout(),
            sidebar_side: default_sidebar_side(),
            sidebar_collapsed: false,
            sidebar_hover: false,
            sidebar_width: default_sidebar_width(),
            sidebar_collapsed_width: default_sidebar_collapsed_width(),
            address_hover: false,
            transparency: false,
            density: default_density(),
            text_size: default_text_size(),
            reduce_motion: false,
            high_contrast: false,
            strong_focus: false,
            gesture_left: default_gesture_action(),
            gesture_right: default_gesture_action(),
            gesture_up: default_gesture_action(),
            gesture_down: default_gesture_action(),
            downloads_directory: String::new(),
            ask_download_location: false,
            shortcut_focus_address: default_shortcut_focus(),
            shortcut_command_palette: default_shortcut_palette(),
            shortcut_new_tab: default_shortcut_new_tab(),
            shortcut_close_tab: default_shortcut_close_tab(),
            minimal_chrome: false,
            corner_radius: default_corner_radius(),
            corner_top_left: default_corner_top_left(),
            corner_top_right: default_corner_top_right(),
            corner_bottom_left: false,
            corner_bottom_right: false,
            restore_tabs: default_restore_tabs(),
            home_wallpaper: String::new(),
            home_favorites_mode: default_home_display(),
            home_history_mode: default_home_display(),
            home_show_favorites: default_true(),
            home_show_history: default_true(),
        }
    }
}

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClosedTabEntry {
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub group: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NamedSession {
    pub name: String,
    pub tabs: Vec<ClosedTabEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SitePermission {
    pub site: String,
    pub permission: String,
    pub allowed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TabState {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub scroll_y: u32,
    pub form_state: String,
    #[serde(default)]
    pub residency: TabResidency,
    #[serde(default)]
    pub last_used: u64,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub group: Option<String>,
}

pub fn normalize_tab_group(name: Option<String>) -> Result<Option<String>, &'static str> {
    let group = name
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if group
        .as_ref()
        .is_some_and(|value| value.chars().count() > 32 || value.chars().any(char::is_control))
    {
        return Err("group name must contain at most 32 printable characters");
    }
    Ok(group)
}

pub fn assign_tab_group(tab: &mut TabState, name: Option<String>) -> Result<(), &'static str> {
    tab.group = normalize_tab_group(name)?;
    if tab.group.is_some() {
        tab.pinned = false;
    }
    Ok(())
}

pub fn incomplete_download_error(received: u64, expected: Option<u64>) -> Option<String> {
    expected
        .filter(|total| *total > 0 && received < *total)
        .map(|total| format!("Incomplete download: received {received} of {total} bytes"))
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SessionState {
    pub active: usize,
    pub tabs: Vec<TabState>,
    #[serde(default)]
    pub next_id: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TabResidency {
    RestoredUnloaded,
    Live,
    Discarded,
}

impl Default for TabResidency {
    fn default() -> Self {
        Self::Live
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscardEligibility {
    pub active: bool,
    pub unsaved_input: bool,
    pub active_work: bool,
    pub private_session: bool,
}

impl DiscardEligibility {
    pub fn allowed(self) -> bool {
        !self.active && !self.unsaved_input && !self.active_work && !self.private_session
    }
}

/// Select the least-recently-used live background tab once the inactive-view
/// cap is exceeded. Unknown or dirty tabs are deliberately not candidates.
pub fn choose_lru_victim(
    tabs: &[TabState],
    active_id: u64,
    max_live_inactive: usize,
) -> Option<u64> {
    let live_inactive = tabs
        .iter()
        .filter(|tab| {
            tab.id != active_id && tab.residency == TabResidency::Live && tab.form_state.is_empty()
        })
        .count();
    if live_inactive <= max_live_inactive {
        return None;
    }
    tabs.iter()
        .filter(|tab| {
            tab.id != active_id && tab.residency == TabResidency::Live && tab.form_state.is_empty()
        })
        .min_by_key(|tab| tab.last_used)
        .map(|tab| tab.id)
}

impl SessionState {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            active: 0,
            next_id: 2,
            tabs: vec![TabState {
                id: 1,
                title: "New tab".into(),
                url: url.into(),
                scroll_y: 0,
                form_state: String::new(),
                residency: TabResidency::Live,
                last_used: 0,
                pinned: false,
                group: None,
            }],
        }
    }

    pub fn add_tab(&mut self, url: impl Into<String>) -> usize {
        let id = if self.next_id == 0 { 1 } else { self.next_id };
        self.next_id = id.saturating_add(1);
        self.tabs.push(TabState {
            id,
            title: "New tab".into(),
            url: url.into(),
            scroll_y: 0,
            form_state: String::new(),
            residency: TabResidency::Live,
            last_used: 0,
            pinned: false,
            group: None,
        });
        self.active = self.tabs.len() - 1;
        self.active
    }

    pub fn normalize_ids(&mut self) {
        let mut next = self.next_id.max(1);
        for (index, tab) in self.tabs.iter_mut().enumerate() {
            if tab.id == 0 {
                tab.id = index as u64 + 1;
            }
            next = next.max(tab.id.saturating_add(1));
        }
        self.next_id = next;
        self.active = self.active.min(self.tabs.len().saturating_sub(1));
    }

    pub fn close_tab(&mut self, index: usize) {
        if self.tabs.len() <= 1 || index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        self.active = self.active.min(self.tabs.len() - 1);
    }
}

pub fn encode_session(session: &SessionState) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(session)
}
pub fn decode_session(input: &str) -> Result<SessionState, serde_json::Error> {
    let mut session: SessionState = serde_json::from_str(input)?;
    session.normalize_ids();
    Ok(session)
}

pub fn save_session_atomic(path: &std::path::Path, session: &SessionState) -> std::io::Result<()> {
    let body = encode_session(session).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, body)?;
    std::fs::rename(tmp, path)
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

pub fn normalize_address(input: &str, search_provider: &str) -> Result<String, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("Enter a web address or search terms".into());
    }
    if input == HOME_PAGE_URL || input == "lumen://home/" {
        return Ok(HOME_PAGE_URL.to_string());
    }
    if input == SETTINGS_PAGE_URL || input == "lumen://settings/" {
        return Ok(SETTINGS_PAGE_URL.to_string());
    }
    if input.starts_with("https://") || input.starts_with("http://") || input.starts_with("file://")
    {
        return Ok(input.to_string());
    }
    if input.contains("://") || input.starts_with("javascript:") || input.starts_with("data:") {
        return Err("That address scheme is not supported".into());
    }
    let looks_like_domain = !input.chars().any(char::is_whitespace)
        && (input == "localhost"
            || input.starts_with("localhost:")
            || input.parse::<std::net::IpAddr>().is_ok()
            || input.contains('.'));
    if looks_like_domain {
        return Ok(format!("https://{input}"));
    }
    let provider = if search_provider.contains("{query}") {
        search_provider
    } else {
        DEFAULT_SEARCH_PROVIDER
    };
    Ok(provider.replace("{query}", &urlencoding(input)))
}

fn urlencoding(input: &str) -> String {
    input
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            b' ' => "+".into(),
            other => format!("%{other:02X}"),
        })
        .collect()
}
