use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
fn default_shortcut_focus() -> String {
    "Ctrl+L".into()
}
fn default_shortcut_palette() -> String {
    "Ctrl+K".into()
}
fn default_shortcut_new_tab() -> String {
    "Ctrl+T".into()
}
fn default_shortcut_close_tab() -> String {
    "Ctrl+W".into()
}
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
