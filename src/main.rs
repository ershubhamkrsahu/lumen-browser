#![recursion_limit = "256"]
use base64::Engine as _;
use gtk::atk::prelude::*;
use gtk::prelude::*;
mod bridge;
mod chrome_actions;
mod chrome_geometry;
mod download_manager;
mod home;
mod instrumentation;
mod layout_probe;
mod library_pages;
mod lifecycle;
mod native_chrome;
mod navigation;
mod persistence;
mod preference_commands;
mod privacy;
mod react_chrome;
mod session_actions;
mod settings_page;
mod shell_bridge;
mod shell_panel;
mod shell_state;
mod tabs;
mod wallpaper;
mod webview;
use chrome_actions::{
    close_find, handle_shortcut, native_shortcut_matches, open_find, open_tab_search, perform_find,
    show_main_menu,
};
use chrome_geometry::chrome_hover_bands;
use download_manager::{
    assign_download_destination, cancel_download, choose_download_destination,
    choose_download_folder, dismiss_download, download_filename, format_bytes, open_download,
    open_downloads_folder, preference_downloads_directory, retry_download, show_download_folder,
    show_downloads, track_download, unique_download_path_in, DownloadRecord,
};
use home::render_home_page;
use instrumentation::{
    report_active_viewport, start_https_check, start_live_state_acceptance,
    start_ten_tab_benchmark, start_viewport_check,
};
use library_pages::{show_bookmarks, show_history};
use lifecycle::open_private_window;
use lumen_browser::{
    assign_tab_group, choose_lru_victim, incomplete_download_error, normalize_address,
    save_data_atomic, Bookmark, ClosedTabEntry, HistoryEntry, NamedSession, PersistentData,
    Preferences, SessionState, SitePermission, TabResidency, TabState,
};
use native_chrome::{
    apply_native_widget_theme, icon_button, install_chrome_css, toolbar_height, trace_shell_pointer,
};
use navigation::{allowed_navigation, fixture_url, navigate_from_address, zoom_for_url};
use persistence::{data_path, load_data, persist_session};
use privacy::{
    active_site_from_browser, clear_browsing_data, install_controlled_privacy_filter,
    refresh_privacy_filters, set_site_permission, show_privacy, show_site_data, site_key,
};
use react_chrome::install_react_chrome;
use session_actions::{
    apply_browser_gesture, delete_named_session, gesture_ipc_token, reopen_closed_tab,
    restore_named_session, save_named_session, toggle_bookmark, valid_keyboard_shortcut,
};
use settings_page::{set_chrome_theme, show_about, show_settings};
use shell_bridge::{apply_shell_command, build_shell_view};
use shell_panel::{
    broadcast_shell_state, close_settings, mark_tab_loading, notify_shell, open_page_panel,
    open_settings, update_loading_overlay,
};
use shell_state::shell_state;
use std::{
    borrow::Cow, cell::RefCell, collections::HashMap, path::PathBuf, ptr, rc::Rc, time::Duration,
};
use tabs::{
    add_metadata_tab, add_tab, close_active_tab, close_tab, discard_oldest_background, discard_tab,
    focus_active_page, native_view_for_tab, network_enabled, new_tab_url, search_home_url,
    set_tab_group, switch_tab, toggle_tab_pinned, with_active, with_tab,
};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    platform::unix::WindowExtUnix,
    window::WindowBuilder,
};
use wallpaper::{
    choose_custom_wallpaper, custom_wallpapers_dir, image_mime_for_path, is_valid_wallpaper_value,
    list_custom_wallpapers, reload_home_tabs, remove_custom_wallpaper, safe_wallpaper_filename,
    ui_asset_root,
};
use webkit2gtk::glib::{self, translate::ToGlibPtr};
use webkit2gtk::{
    DownloadExt, FindControllerExt, GeolocationPermissionRequest, HitTestResultExt,
    NotificationPermissionRequest, PermissionRequestExt, URIRequestExt, URIResponseExt,
    UserContentManagerExt, UserMediaPermissionRequest, UserMediaPermissionRequestExt,
    WebContextExt, WebViewExt, WebsiteDataManagerExt, WebsiteDataManagerExtManual,
    WebsiteDataTypes,
};
use webkit2gtk_sys as webkit_ffi;
use webview::build_view;
use wry::{NewWindowResponse, WebView, WebViewBuilder, WebViewBuilderExtUnix, WebViewExtUnix};

struct Tab {
    id: u64,
    state: TabState,
    favicon_data_url: Option<String>,
    loading: bool,
    load_progress: f64,
    view: Option<WebView>,
    tab_button: gtk::Button,
    tab_container: gtk::Box,
}
struct Browser {
    tabs: Vec<Tab>,
    session: SessionState,
    active_id: Option<u64>,
    next_id: u64,
    tab_bar: gtk::Box,
    content: gtk::Box,
    address: gtk::Entry,
    status: gtk::Label,
    auto_reclaim_limit: Option<usize>,
    usage_counter: u64,
    https_check_stage: u8,
    bookmarks: Vec<Bookmark>,
    history: Vec<HistoryEntry>,
    closed_tabs: Vec<ClosedTabEntry>,
    named_sessions: Vec<NamedSession>,
    site_permissions: Vec<SitePermission>,
    search_provider: String,
    private_mode: bool,
    protection_enabled: bool,
    protection_exceptions: Vec<String>,
    preferences: Preferences,
    settings_window: Option<gtk::Window>,
    shell_views: Option<Rc<RefCell<Vec<WebView>>>>,
    settings_host: Option<gtk::Box>,
    loading_bar: Option<gtk::ProgressBar>,
    hovered_link: Option<gtk::Label>,
    settings_open: bool,
    panel_page: String,
    settings_return_tab: Option<u64>,
    chrome_focused: bool,
    chrome_popup_open: bool,
    sidebar_hovered: bool,
    toolbar_hovered: bool,
    sidebar_revealed: bool,
    toolbar_revealed: bool,
    last_toolbar_press: (i32, i32, u32),
    gtk_window: Option<gtk::Window>,
    main_menu: Option<gtk::Popover>,
    toolbar_host: Option<gtk::Box>,
    sidebar_host: Option<gtk::Box>,
    top_sensor: Option<gtk::EventBox>,
    side_sensor: Option<gtk::EventBox>,
    find_ui: Option<FindUi>,
    find_connected: std::collections::HashSet<u64>,
    tab_search_ui: Option<TabSearchUi>,
    tab_search_anchor: Option<gtk::Widget>,
    downloads: Vec<DownloadRecord>,
    download_handles: HashMap<u64, webkit2gtk::Download>,
    next_download_id: u64,
    downloads_window: Option<gtk::Window>,
    downloads_list: Option<gtk::Box>,
}

#[derive(Clone)]
struct FindUi {
    host: gtk::Box,
    entry: gtk::Entry,
    count: gtk::Label,
    active_tab: Rc<std::cell::Cell<Option<u64>>>,
}

#[derive(Clone)]
struct TabSearchUi {
    popover: gtk::Popover,
    entry: gtk::Entry,
    results: gtk::ListBox,
}

fn main() -> wry::Result<()> {
    lifecycle::run()
}
