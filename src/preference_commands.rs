use super::*;

pub(super) fn set_preference_command(
    browser: &Rc<RefCell<Browser>>,
    key: String,
    value: serde_json::Value,
) {
    let changed = {
        let mut app = browser.borrow_mut();
        let changed = match key.as_str() {
            "theme" => value
                .as_str()
                .filter(|v| matches!(*v, "dark" | "light" | "system"))
                .map(|v| app.preferences.theme = v.to_string())
                .is_some(),
            "accent" => value
                .as_str()
                .filter(|v| {
                    v.len() == 7
                        && v.starts_with('#')
                        && v[1..].chars().all(|c| c.is_ascii_hexdigit())
                })
                .map(|v| app.preferences.accent = v.to_ascii_uppercase())
                .is_some(),
            "layout" => value
                .as_str()
                .filter(|v| matches!(*v, "vertical" | "compact"))
                .map(|v| app.preferences.layout = v.to_string())
                .is_some(),
            "sidebarSide" => value
                .as_str()
                .filter(|v| matches!(*v, "left" | "right"))
                .map(|v| app.preferences.sidebar_side = v.to_string())
                .is_some(),
            "sidebarCollapsed" => value
                .as_bool()
                .map(|v| app.preferences.sidebar_collapsed = v)
                .is_some(),
            "sidebarHover" => value
                .as_bool()
                .map(|v| app.preferences.sidebar_hover = v)
                .is_some(),
            "sidebarWidth" => value
                .as_u64()
                .filter(|v| (180..=360).contains(v))
                .map(|v| app.preferences.sidebar_width = v as u16)
                .is_some(),
            "sidebarCollapsedWidth" => value
                .as_u64()
                .filter(|v| (28..=64).contains(v))
                .map(|v| app.preferences.sidebar_collapsed_width = v as u16)
                .is_some(),
            "addressHover" => value
                .as_bool()
                .map(|v| app.preferences.address_hover = v)
                .is_some(),
            "minimalChrome" | "minimalLumen" => value
                .as_bool()
                .map(|v| {
                    app.preferences.minimal_chrome = v;
                    if v {
                        app.chrome_focused = false;
                        app.chrome_popup_open = false;
                        app.toolbar_hovered = false;
                        app.sidebar_hovered = false;
                    }
                })
                .is_some(),
            "cornerRadius" => value
                .as_u64()
                .filter(|v| *v <= 24)
                .map(|v| app.preferences.corner_radius = v as u16)
                .is_some(),
            "cornerTopLeft" => value
                .as_bool()
                .map(|v| app.preferences.corner_top_left = v)
                .is_some(),
            "cornerTopRight" => value
                .as_bool()
                .map(|v| app.preferences.corner_top_right = v)
                .is_some(),
            "cornerBottomLeft" => value
                .as_bool()
                .map(|v| app.preferences.corner_bottom_left = v)
                .is_some(),
            "cornerBottomRight" => value
                .as_bool()
                .map(|v| app.preferences.corner_bottom_right = v)
                .is_some(),
            "roundedCorners" => value
                .as_bool()
                .map(|v| {
                    app.preferences.corner_top_left = v;
                    app.preferences.corner_top_right = v;
                    app.preferences.corner_bottom_left = v;
                    app.preferences.corner_bottom_right = v;
                    if v && app.preferences.corner_radius == 0 {
                        app.preferences.corner_radius = 10;
                    }
                })
                .is_some(),
            "transparency" => value
                .as_bool()
                .map(|v| app.preferences.transparency = v)
                .is_some(),
            "density" => value
                .as_str()
                .filter(|v| matches!(*v, "compact" | "comfortable"))
                .map(|v| app.preferences.density = v.to_string())
                .is_some(),
            "textSize" => value
                .as_str()
                .filter(|v| matches!(*v, "small" | "default" | "large" | "xlarge"))
                .map(|v| app.preferences.text_size = v.to_string())
                .is_some(),
            "reduceMotion" => value
                .as_bool()
                .map(|v| app.preferences.reduce_motion = v)
                .is_some(),
            "highContrast" => value
                .as_bool()
                .map(|v| app.preferences.high_contrast = v)
                .is_some(),
            "strongFocus" => value
                .as_bool()
                .map(|v| app.preferences.strong_focus = v)
                .is_some(),
            "downloadsDirectory" => value
                .as_str()
                .map(str::trim)
                .filter(|path| path.is_empty() || PathBuf::from(path).is_absolute())
                .map(|path| app.preferences.downloads_directory = path.to_string())
                .is_some(),
            "askDownloadLocation" => value
                .as_bool()
                .map(|v| app.preferences.ask_download_location = v)
                .is_some(),
            "shortcutFocusAddress"
            | "shortcutCommandPalette"
            | "shortcutNewTab"
            | "shortcutCloseTab" => value
                .as_str()
                .filter(|v| valid_keyboard_shortcut(v))
                .map(|v| match key.as_str() {
                    "shortcutFocusAddress" => {
                        app.preferences.shortcut_focus_address = v.to_string()
                    }
                    "shortcutCommandPalette" => {
                        app.preferences.shortcut_command_palette = v.to_string()
                    }
                    "shortcutNewTab" => app.preferences.shortcut_new_tab = v.to_string(),
                    _ => app.preferences.shortcut_close_tab = v.to_string(),
                })
                .is_some(),
            "gestureLeft" | "gestureRight" | "gestureUp" | "gestureDown" => value
                .as_str()
                .filter(|v| {
                    matches!(
                        *v,
                        "none"
                            | "back"
                            | "forward"
                            | "reload"
                            | "newTab"
                            | "closeTab"
                            | "restoreClosedTab"
                    )
                })
                .map(|v| match key.as_str() {
                    "gestureLeft" => app.preferences.gesture_left = v.to_string(),
                    "gestureRight" => app.preferences.gesture_right = v.to_string(),
                    "gestureUp" => app.preferences.gesture_up = v.to_string(),
                    _ => app.preferences.gesture_down = v.to_string(),
                })
                .is_some(),
            "searchProvider" => value
                .as_str()
                .map(str::trim)
                .filter(|v| {
                    v.contains("{query}")
                        && (v.starts_with("https://")
                            || v.starts_with("http://localhost")
                            || v.starts_with("http://127.0.0.1"))
                })
                .map(|v| app.search_provider = v.to_string())
                .is_some(),
            "restoreTabs" => value
                .as_bool()
                .map(|v| app.preferences.restore_tabs = v)
                .is_some(),
            "homeWallpaper" => value
                .as_str()
                .map(str::trim)
                .filter(|v| is_valid_wallpaper_value(v))
                .map(|v| app.preferences.home_wallpaper = v.to_string())
                .is_some(),
            "homeFavoritesMode" => value
                .as_str()
                .filter(|v| matches!(*v, "hover" | "always" | "off"))
                .map(|v| {
                    app.preferences.home_favorites_mode = v.to_string();
                    app.preferences.home_show_favorites = v != "off";
                })
                .is_some(),
            "homeHistoryMode" => value
                .as_str()
                .filter(|v| matches!(*v, "hover" | "always" | "off"))
                .map(|v| {
                    app.preferences.home_history_mode = v.to_string();
                    app.preferences.home_show_history = v != "off";
                })
                .is_some(),
            "homeShowFavorites" => value
                .as_bool()
                .map(|v| {
                    app.preferences.home_show_favorites = v;
                    app.preferences.home_favorites_mode = if v { "hover" } else { "off" }.into();
                })
                .is_some(),
            "homeShowHistory" => value
                .as_bool()
                .map(|v| {
                    app.preferences.home_show_history = v;
                    app.preferences.home_history_mode = if v { "hover" } else { "off" }.into();
                })
                .is_some(),
            _ => false,
        };
        if changed {
            persist_session(&app);
        }
        changed
    };
    if changed {
        if key.starts_with("gesture") {
            let app = browser.borrow();
            let gestures = serde_json::json!({
                "left": app.preferences.gesture_left,
                "right": app.preferences.gesture_right,
                "up": app.preferences.gesture_up,
                "down": app.preferences.gesture_down
            });
            let script = format!("window.__lumenGestures = {gestures};");
            for tab in &app.tabs {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script(&script);
                }
            }
        }
        {
            let mut app = browser.borrow_mut();
            if !app.preferences.minimal_chrome && !app.preferences.sidebar_hover {
                app.sidebar_hovered = false;
            }
            if !app.preferences.minimal_chrome && !app.preferences.address_hover {
                app.toolbar_hovered = false;
            }
            if let Some(menu) = app.main_menu.as_ref() {
                apply_native_widget_theme(menu, &app.preferences);
            }
        }
        if matches!(
            key.as_str(),
            "theme"
                | "accent"
                | "searchProvider"
                | "homeWallpaper"
                | "homeFavoritesMode"
                | "homeHistoryMode"
                | "homeShowFavorites"
                | "homeShowHistory"
        ) {
            reload_home_tabs(browser);
        }
        eprintln!("PREFERENCE_CHANGED");
    }
}
