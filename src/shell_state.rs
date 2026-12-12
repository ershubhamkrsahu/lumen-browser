use super::*;

pub(super) fn shell_state(browser: &Browser) -> serde_json::Value {
    let tabs: Vec<_> = browser
        .tabs
        .iter()
        .map(|tab| {
            serde_json::json!({
                "id": tab.id.to_string(),
                "title": tab.state.title,
                "host": tab.state.url,
                "url": tab.state.url,
                "faviconDataUrl": tab.favicon_data_url,
                "workspaceId": "default",
                "active": browser.active_id == Some(tab.id),
                "pinned": tab.state.pinned,
                "group": tab.state.group,
                "loading": tab.loading
            })
        })
        .collect();
    let downloads: Vec<_> = browser
        .downloads
        .iter()
        .map(|download| {
            let progress = download.total.map(|total| {
                if total == 0 {
                    0.0
                } else {
                    (download.received as f64 / total as f64).clamp(0.0, 1.0)
                }
            });
            let bytes = if let Some(total) = download.total {
                format!(
                    "{} / {}",
                    format_bytes(download.received),
                    format_bytes(total)
                )
            } else {
                format!("{} received", format_bytes(download.received))
            };
            serde_json::json!({
                "id": download.id.to_string(),
                "name": download.name,
                "progress": progress,
                "bytes": bytes,
                "done": download.status == "complete",
                "status": download.status,
                "error": download.error
            })
        })
        .collect();
    let can_back = browser
        .tabs
        .iter()
        .find(|t| Some(t.id) == browser.active_id)
        .and_then(|t| t.view.as_ref())
        .is_some_and(|v| v.webview().can_go_back());
    let can_forward = browser
        .tabs
        .iter()
        .find(|t| Some(t.id) == browser.active_id)
        .and_then(|t| t.view.as_ref())
        .is_some_and(|v| v.webview().can_go_forward());
    let is_loading = browser
        .tabs
        .iter()
        .find(|tab| Some(tab.id) == browser.active_id)
        .is_some_and(|tab| tab.loading);
    let custom_wallpapers = list_custom_wallpapers();
    serde_json::json!({
        "tabs": tabs,
        "workspaces": [{"id": "default", "name": "Research", "color": browser.preferences.accent}],
        "activeWorkspaceId": "default",
        "canBack": can_back,
        "canForward": can_forward,
        "isLoading": is_loading,
        "isPrivate": browser.private_mode,
        "sidebarCollapsed": browser.preferences.sidebar_collapsed,
        "sidebarRevealed": browser.sidebar_revealed,
        "sidebarHover": browser.preferences.sidebar_hover,
        "sidebarWidth": browser.preferences.sidebar_width,
        "sidebarCollapsedWidth": browser.preferences.sidebar_collapsed_width,
        "addressHover": browser.preferences.address_hover,
        "minimalChrome": browser.preferences.minimal_chrome,
        "toolbarRevealed": browser.toolbar_revealed,
        "cornerRadius": browser.preferences.corner_radius,
        "cornerTopLeft": browser.preferences.corner_top_left,
        "cornerTopRight": browser.preferences.corner_top_right,
        "cornerBottomLeft": browser.preferences.corner_bottom_left,
        "cornerBottomRight": browser.preferences.corner_bottom_right,
        "transparency": browser.preferences.transparency,
        "layout": browser.preferences.layout,
        "theme": browser.preferences.theme,
        "accent": browser.preferences.accent,
        "sidebarSide": browser.preferences.sidebar_side,
        "density": browser.preferences.density,
        "textSize": browser.preferences.text_size,
        "reduceMotion": browser.preferences.reduce_motion,
        "highContrast": browser.preferences.high_contrast,
        "strongFocus": browser.preferences.strong_focus,
        "gestures": {
            "left": browser.preferences.gesture_left,
            "right": browser.preferences.gesture_right,
            "up": browser.preferences.gesture_up,
            "down": browser.preferences.gesture_down
        },
        "downloadsDirectory": browser.preferences.downloads_directory,
        "askDownloadLocation": browser.preferences.ask_download_location,
        "keyboardShortcuts": {
            "focusAddress": browser.preferences.shortcut_focus_address,
            "commandPalette": browser.preferences.shortcut_command_palette,
            "newTab": browser.preferences.shortcut_new_tab,
            "closeTab": browser.preferences.shortcut_close_tab
        },
        "searchProvider": browser.search_provider,
        "restoreTabs": browser.preferences.restore_tabs,
        "homeWallpaper": browser.preferences.home_wallpaper,
        "homeFavoritesMode": browser.preferences.home_favorites_mode,
        "homeHistoryMode": browser.preferences.home_history_mode,
        "homeShowFavorites": browser.preferences.home_show_favorites,
        "homeShowHistory": browser.preferences.home_show_history,
        "customWallpapers": custom_wallpapers,
        "settingsOpen": browser.settings_open,
        "panelPage": browser.panel_page,
        "bookmarks": browser.bookmarks,
        "history": browser.history,
        "protectionEnabled": browser.protection_enabled,
        "activeSite": active_site_from_browser(browser),
        "protectionExceptions": browser.protection_exceptions,
        "downloads": downloads,
        "recentlyClosedCount": browser.closed_tabs.len(),
        "namedSessions": browser.named_sessions,
        "sitePermissions": browser.site_permissions,
        "engine": {"trackerCount": null, "sandbox": true, "memoryMiB": null}
    })
}
