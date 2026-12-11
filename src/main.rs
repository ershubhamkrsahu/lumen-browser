#![recursion_limit = "256"]
use base64::Engine as _;
use gtk::atk::prelude::*;
use gtk::prelude::*;
mod bridge;
mod layout_probe;
use lumen_browser::{
    assign_tab_group, choose_lru_victim, incomplete_download_error, normalize_address,
    save_data_atomic, Bookmark, ClosedTabEntry, HistoryEntry, NamedSession, PersistentData, Preferences, SitePermission,
    SessionState, TabResidency, TabState,
};
use std::{
    borrow::Cow,
    cell::RefCell,
    collections::HashMap,
    path::PathBuf,
    ptr,
    rc::Rc,
    sync::{Arc, Mutex},
    time::Duration,
};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    platform::unix::WindowExtUnix,
    window::WindowBuilder,
};
use webkit2gtk::glib::{self, translate::ToGlibPtr};
use webkit2gtk::{
    DownloadExt, FindControllerExt, GeolocationPermissionRequest, HitTestResultExt,
    NotificationPermissionRequest, PermissionRequestExt, URIRequestExt, URIResponseExt,
    UserContentManagerExt, UserMediaPermissionRequest, UserMediaPermissionRequestExt,
    WebContextExt, WebViewExt, WebsiteDataManagerExt,
    WebsiteDataManagerExtManual, WebsiteDataTypes,
};
use webkit2gtk_sys as webkit_ffi;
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
struct DownloadRecord {
    id: u64,
    name: String,
    source: String,
    destination: Option<PathBuf>,
    received: u64,
    total: Option<u64>,
    status: String,
    error: Option<String>,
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

struct ReactChrome {
    views: Rc<RefCell<Vec<WebView>>>,
}

fn icon_button(icon: &str, label: &str) -> gtk::Button {
    let button = gtk::Button::from_icon_name(Some(icon), gtk::IconSize::Button);
    button.set_tooltip_text(Some(label));
    if let Some(accessible) = button.accessible() {
        accessible.set_name(label);
    }
    button
}

fn system_prefers_dark() -> bool {
    static SYSTEM_DARK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SYSTEM_DARK.get_or_init(|| {
        gtk::Settings::default()
            .map(|settings| {
                let name = settings.gtk_theme_name().unwrap_or_default();
                settings.is_gtk_application_prefer_dark_theme()
                    || name.to_ascii_lowercase().contains("dark")
            })
            .unwrap_or(false)
    })
}

fn apply_native_widget_theme<W: IsA<gtk::Widget>>(widget: &W, preferences: &Preferences) {
    let context = widget.style_context();
    for theme in ["system", "system-light", "system-dark", "light", "dark"] {
        context.remove_class(&format!("lumen-{theme}"));
    }
    let dark = if preferences.theme == "system" {
        system_prefers_dark()
    } else {
        preferences.theme == "dark"
    };
    // Keep native widgets (menu popover, find bar) on the same light/dark side
    // as the React chrome instead of inheriting the desktop GTK theme.
    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(dark);
    }
    let theme_class = if preferences.theme == "system" {
        if dark {
            "lumen-system-dark".to_string()
        } else {
            "lumen-system-light".to_string()
        }
    } else {
        format!("lumen-{}", preferences.theme)
    };
    context.add_class(&theme_class);
    if preferences.transparency {
        context.add_class("lumen-translucent");
    } else {
        context.remove_class("lumen-translucent");
    }
}

fn toolbar_height(preferences: &Preferences) -> i32 {
    if preferences.text_size == "large" {
        46
    } else if preferences.density == "compact" {
        38
    } else {
        44
    }
}

fn trace_shell_pointer(view: &WebView) {
    if std::env::var_os("LUMEN_TRACE_POINTER").is_none() {
        return;
    }
    view.webview()
        .add_events(gtk::gdk::EventMask::BUTTON_PRESS_MASK);
    view.webview().connect_button_press_event(|_, event| {
        eprintln!(
            "POINTER_TRACE stage=gtk-hit button={} x={:.0} y={:.0}",
            event.button(),
            event.position().0,
            event.position().1
        );
        gtk::glib::Propagation::Proceed
    });
}

fn install_chrome_css() {
    let provider = gtk::CssProvider::new();
    let css = r#"
        window.lumen-native-window { background-color: transparent; }
        #lumen-top-sensor, #lumen-side-sensor { background-color: transparent; background-image: none; border: none; box-shadow: none; }
        .lumen-translucent { background-color: alpha(@theme_bg_color, 0.86); background-image: none; }
        popover.lumen-main-menu { padding: 5px; border-radius: 10px; }
        popover.lumen-main-menu button { min-height: 28px; padding: 4px 10px; margin: 0; background: transparent; background-image: none; border: none; border-radius: 6px; box-shadow: none; }
        popover.lumen-main-menu button:hover { background-color: alpha(@theme_fg_color, 0.08); }
        popover.lumen-main-menu button:active { background-color: alpha(@theme_fg_color, 0.14); }
        #lumen-find-bar { padding: 6px; border-radius: 8px; border: 1px solid alpha(@theme_fg_color, 0.16); background-color: @theme_bg_color; box-shadow: 0 4px 16px alpha(#000000, 0.22); }
        #lumen-find-bar entry { min-width: 220px; }
        #lumen-find-bar label { padding: 0 4px; color: @theme_fg_color; }
        #lumen-loading-bar { min-height: 3px; padding: 0; background: transparent; box-shadow: none; }
        #lumen-loading-bar trough { min-height: 3px; border: none; border-radius: 0; background: transparent; box-shadow: none; }
        #lumen-loading-bar progress { min-height: 3px; border: none; border-radius: 0; background: @theme_selected_bg_color; box-shadow: none; }
        #lumen-link-preview { padding: 5px 9px; border-radius: 6px; border: 1px solid alpha(@theme_fg_color, 0.15); background: alpha(@theme_bg_color, 0.94); color: @theme_fg_color; font-size: 11px; box-shadow: 0 2px 10px alpha(#000000, 0.18); }
        .lumen-tab { padding: 5px 8px; border-radius: 6px; }
        .lumen-tab.lumen-active-tab { background-color: @theme_selected_bg_color; color: @theme_selected_fg_color; border: 1px solid @theme_selected_bg_color; font-weight: 600; }
        .lumen-tab-close { padding: 4px 7px; color: @theme_fg_color; }
        #private-indicator { color: @warning_color; font-weight: 700; padding: 0 6px; }
        entry:focus { border: 2px solid @theme_selected_bg_color; }
    "#;
    let _ = provider.load_from_data(css.as_bytes());
    if let Some(screen) = gtk::gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn main() -> wry::Result<()> {
    configure_runtime();
    std::env::set_var("WEBKIT_FORCE_SANDBOX", "1");
    gtk::init().expect("initialize GTK before configuring WebKit");
    install_chrome_css();
    if std::env::var_os("LUMEN_LIGHT_DEMO").is_some() {
        set_chrome_theme(false);
    }
    let event_loop = EventLoop::new();
    let window_size = std::env::var("LUMEN_WINDOW_SIZE")
        .ok()
        .and_then(|value| {
            let (width, height) = value.split_once('x')?;
            Some(tao::dpi::LogicalSize::new(
                width.parse::<f64>().ok()?,
                height.parse::<f64>().ok()?,
            ))
        })
        .unwrap_or_else(|| tao::dpi::LogicalSize::new(1100.0, 760.0));
    let window = WindowBuilder::new()
        .with_decorations(false)
        .with_transparent(true)
        .with_title(if std::env::var_os("LUMEN_PRIVATE").is_some() {
            "Lumen Browser — Private"
        } else {
            "Lumen Browser"
        })
        .with_inner_size(window_size)
        .build(&event_loop)
        .expect("create browser window");
    let root = window.default_vbox().expect("Tao GTK root container");
    window
        .gtk_window()
        .style_context()
        .add_class("lumen-native-window");
    let chrome = gtk::Box::new(gtk::Orientation::Vertical, 6);
    chrome.set_margin_top(8);
    chrome.set_margin_start(8);
    chrome.set_margin_end(8);
    chrome.set_margin_bottom(6);
    let navigation = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let back = icon_button("go-previous-symbolic", "Back");
    let forward = icon_button("go-next-symbolic", "Forward");
    let reload = icon_button("view-refresh-symbolic", "Reload");
    let address = gtk::Entry::new();
    address.set_hexpand(true);
    address.set_text("Fixture A");
    let go = icon_button("system-search-symbolic", "Go");
    let new_tab = icon_button("list-add-symbolic", "New tab");
    navigation.pack_start(&back, false, false, 0);
    navigation.pack_start(&forward, false, false, 0);
    navigation.pack_start(&reload, false, false, 0);
    navigation.pack_start(&address, true, true, 0);
    navigation.pack_start(&go, false, false, 0);
    let tab_bar = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    let tab_scroll = gtk::ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    tab_scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Never);
    tab_scroll.set_hexpand(true);
    tab_scroll.add(&tab_bar);
    let tab_strip = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    tab_strip.pack_start(&tab_scroll, true, true, 0);
    tab_strip.pack_end(&new_tab, false, false, 0);
    let status = gtk::Label::new(Some("Ready: local fixtures only"));
    status.set_xalign(0.0);
    chrome.pack_start(&navigation, false, false, 0);
    chrome.pack_start(&tab_strip, false, false, 0);
    chrome.pack_start(&status, false, false, 0);
    root.pack_start(&chrome, false, false, 0);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.set_vexpand(true);
    content.set_hexpand(true);
    root.pack_start(&content, true, true, 0);
    let cli_url = startup_url();
    let has_test_mode = std::env::var_os("LUMEN_ACCEPTANCE").is_some()
        || std::env::var_os("LUMEN_UI_DEMO").is_some()
        || std::env::var_os("LUMEN_BENCHMARK").is_some()
        || std::env::var_os("LUMEN_HTTPS_CHECK").is_some();
    let default_start_url = if has_test_mode || !network_enabled() {
        fixture_url("page-a.html")
    } else {
        lumen_browser::HOME_PAGE_URL.to_string()
    };
    let mut data = load_data().unwrap_or_else(|| {
        PersistentData::from_session(SessionState::new(default_start_url.clone()))
    });
    if cli_url.is_none() && !data.preferences.restore_tabs {
        data.session = SessionState::new(lumen_browser::HOME_PAGE_URL);
    }
    // Older releases persisted Settings as a tab. Restore those entries as Home.
    for tab in &mut data.session.tabs {
        if tab.url == lumen_browser::SETTINGS_PAGE_URL {
            tab.url = lumen_browser::HOME_PAGE_URL.into();
            tab.title = "Home".into();
        }
    }
    let session = data.session;
    let active_index = session.active.min(session.tabs.len().saturating_sub(1));
    let active_state = session.tabs.get(active_index).cloned();
    let mut session = session;
    if active_index < session.tabs.len() && active_index != 0 {
        let active = session.tabs.remove(active_index);
        session.tabs.insert(0, active);
        session.active = 0;
    }
    let active_id = active_state.as_ref().map(|state| state.id).unwrap_or(1);
    let active_url = cli_url
        .or_else(|| {
            active_state
                .map(|state| state.url)
                .or_else(|| Some(default_start_url))
        })
        .unwrap();
    let restored_background = session.tabs.iter().skip(1).cloned().collect::<Vec<_>>();
    let browser = Rc::new(RefCell::new(Browser {
        tabs: Vec::new(),
        session,
        active_id: None,
        next_id: active_id,
        tab_bar,
        content: content.clone(),
        address,
        status,
        auto_reclaim_limit: std::env::var("LUMEN_AUTO_RECLAIM_LIMIT")
            .ok()
            .and_then(|value| value.parse().ok()),
        usage_counter: 0,
        https_check_stage: 0,
        bookmarks: data.bookmarks,
        history: data.history,
        closed_tabs: data.recently_closed,
        named_sessions: data.named_sessions,
        site_permissions: data.site_permissions,
        search_provider: data.search_provider,
        private_mode: std::env::var_os("LUMEN_PRIVATE").is_some(),
        protection_enabled: true,
        protection_exceptions: Vec::new(),
        preferences: data.preferences,
        settings_window: None,
        shell_views: None,
        settings_host: None,
        loading_bar: None,
        hovered_link: None,
        settings_open: false,
        panel_page: "settings".into(),
        settings_return_tab: None,
        chrome_focused: false,
        chrome_popup_open: false,
        sidebar_hovered: false,
        toolbar_hovered: false,
        sidebar_revealed: false,
        toolbar_revealed: false,
        last_toolbar_press: (0, 0, 0),
        gtk_window: Some(window.gtk_window().clone().upcast()),
        main_menu: None,
        toolbar_host: None,
        sidebar_host: None,
        top_sensor: None,
        side_sensor: None,
        find_ui: None,
        find_connected: std::collections::HashSet::new(),
        tab_search_ui: None,
        tab_search_anchor: None,
        downloads: Vec::new(),
        download_handles: HashMap::new(),
        next_download_id: 1,
        downloads_window: None,
        downloads_list: None,
    }));
    add_tab(&browser, active_url);
    for state in restored_background {
        add_metadata_tab(&browser, state);
    }
    if std::env::var_os("LUMEN_UI_DEMO").is_some() {
        for index in 2..=5 {
            add_tab(&browser, fixture_url(&format!("workload-{index:02}.html")));
        }
    }
    let react_chrome = if std::env::var_os("LUMEN_REACT_NATIVE").is_some() {
        Some(install_react_chrome(&browser, &root, &chrome, &content)?)
    } else {
        None
    };
    let privacy_button = gtk::Button::with_label("Privacy");
    navigation.pack_start(&privacy_button, false, false, 0);
    let menu_button = gtk::Button::with_label("☰");
    menu_button.set_tooltip_text(Some("Main menu"));
    navigation.pack_start(&menu_button, false, false, 0);
    if std::env::var_os("LUMEN_PRIVATE").is_some() {
        let indicator = gtk::Label::new(Some("Private window"));
        indicator.set_widget_name("private-indicator");
        navigation.pack_start(&indicator, false, false, 0);
    }
    wire_chrome(
        &browser,
        back,
        forward,
        reload,
        go,
        new_tab,
        privacy_button,
        menu_button,
    );
    let address_for_shortcut = browser.borrow().address.clone();
    let browser_for_shortcuts = Rc::clone(&browser);
    let react_for_shortcuts = react_chrome;
    window.gtk_window().connect_key_press_event(move |_, event| {
        if let Some(chrome) = react_for_shortcuts.as_ref() {
            let (focus_shortcut, palette_shortcut) = {
                let app = browser_for_shortcuts.borrow();
                (app.preferences.shortcut_focus_address.clone(), app.preferences.shortcut_command_palette.clone())
            };
            if native_shortcut_matches(event, &palette_shortcut) {
                if let Some(shell) = chrome.views.borrow().first() {
                    let _ = shell.evaluate_script("window.__lumenOpenPalette?.()");
                }
                return gtk::glib::Propagation::Stop;
            }
            if native_shortcut_matches(event, &focus_shortcut) {
                eprintln!("REACT_SHORTCUT ctrl+l");
                let (toolbar_host, top_sensor) = {
                    let mut app = browser_for_shortcuts.borrow_mut();
                    app.chrome_focused = true;
                    app.toolbar_revealed = true;
                    (app.toolbar_host.clone(), app.top_sensor.clone())
                };
                if let Some(host) = toolbar_host {
                    host.show_all();
                }
                if let Some(sensor) = top_sensor {
                    sensor.hide();
                }
                broadcast_shell_state(&browser_for_shortcuts, &chrome.views);
                if let Some(toolbar) = chrome.views.borrow().first() {
                    let _ = toolbar.focus();
                    // The native shortcut can arrive before React has mounted its
                    // toolbar input. Retry briefly so the first Ctrl+L after
                    // launcher startup behaves the same as later presses.
                    let script = if std::env::var_os("LUMEN_TRACE_POINTER").is_some() {
                        "(() => { let tries = 0; const focusAddress = () => { if (typeof window.__lumenFocusAddress === 'function') { window.__lumenFocusAddress(); setTimeout(() => { const input = document.querySelector('.omnibox input'); if (input && window.ipc) { const detail = `active=${document.activeElement === input} selected=${input.selectionStart}:${input.selectionEnd} length=${input.value.length}`; window.ipc.postMessage(JSON.stringify({kind:'browser-command',command:{type:'pointerTrace',stage:'omnibox-select',detail}})); } }, 50); } else if (++tries < 80) { setTimeout(focusAddress, 25); } else if (window.ipc) { window.ipc.postMessage(JSON.stringify({kind:'browser-command',command:{type:'pointerTrace',stage:'omnibox-select',detail:'handler-missing-after-retry'}})); } }; focusAddress(); })()"
                    } else {
                        // Keep production logs quiet while using the same retry
                        // behavior as the opt-in traced path.
                        "(() => { let tries = 0; const focusAddress = () => { if (typeof window.__lumenFocusAddress === 'function') { window.__lumenFocusAddress(); } else if (++tries < 80) { setTimeout(focusAddress, 25); } }; focusAddress(); })()"
                    };
                    let _ = toolbar.evaluate_script(script);
                }
                return gtk::glib::Propagation::Stop;
            }
        }
        let result = handle_shortcut(&browser_for_shortcuts, &address_for_shortcut, event);
        if let Some(chrome) = react_for_shortcuts.as_ref() {
            broadcast_shell_state(&browser_for_shortcuts, &chrome.views);
        }
        result
    });
    root.show_all();
    // `show_all` also reveals every WebView packed into the shared page box.
    // Reapply the active-tab visibility after GTK has realized the tree.
    let (active_tab, tab_views) = {
        let app = browser.borrow();
        (
            app.active_id,
            app.tabs
                .iter()
                .filter_map(|tab| {
                    tab.view
                        .as_ref()
                        .map(|view| (tab.id, view.webview().clone()))
                })
                .collect::<Vec<_>>(),
        )
    };
    for (id, view) in tab_views {
        let _ = view.set_visible(Some(id) == active_tab);
    }
    let (settings_host, hovered_link, find_ui) = {
        let app = browser.borrow();
        (
            app.settings_host.clone(),
            app.hovered_link.clone(),
            app.find_ui.clone(),
        )
    };
    if let Some(host) = settings_host {
        host.hide();
    }
    if let Some(link) = hovered_link {
        link.hide();
    }
    update_loading_overlay(&browser);
    if let Some(find) = find_ui {
        find.host.hide();
    }
    {
        let (minimal, toolbar_host, top_sensor, sidebar_host, side_sensor) = {
            let app = browser.borrow();
            (
                app.preferences.minimal_chrome,
                app.toolbar_host.clone(),
                app.top_sensor.clone(),
                app.sidebar_host.clone(),
                app.side_sensor.clone(),
            )
        };
        let auto_toolbar = minimal;
        if let Some(host) = toolbar_host {
            if auto_toolbar {
                host.hide();
            } else {
                host.show_all();
            }
        }
        if let Some(sensor) = top_sensor {
            if auto_toolbar {
                sensor.show();
            } else {
                sensor.hide();
            }
        }
        if let Some(host) = sidebar_host {
            if minimal {
                host.hide();
            } else {
                host.show_all();
            }
        }
        if let Some(sensor) = side_sensor {
            if minimal {
                sensor.show();
            } else {
                sensor.hide();
            }
        }
    }
    if std::env::var("LUMEN_ACCEPTANCE").as_deref() == Ok("live-state") {
        start_live_state_acceptance(Rc::clone(&browser));
    }
    if std::env::var_os("LUMEN_REACT_SETTINGS_DEMO").is_some()
        && std::env::var_os("LUMEN_REACT_NATIVE").is_some()
    {
        let app = Rc::clone(&browser);
        gtk::glib::timeout_add_local_once(Duration::from_millis(800), move || {
            open_settings(&app);
            notify_shell(&app);
        });
    }
    if std::env::var("LUMEN_VIEWPORT_CHECK").is_ok() {
        start_viewport_check(Rc::clone(&browser));
        let app = Rc::clone(&browser);
        window.gtk_window().connect_size_allocate(move |_, _| {
            let app = Rc::clone(&app);
            gtk::glib::idle_add_local_once(move || report_active_viewport(&app, "resize"));
        });
    }
    if std::env::var("LUMEN_HTTPS_CHECK").as_deref() == Ok("1") {
        start_https_check(Rc::clone(&browser));
    }
    if std::env::var_os("LUMEN_SETTINGS_DEMO").is_some() {
        show_settings(&browser);
    }
    if std::env::var_os("LUMEN_PRIVACY_DEMO").is_some() {
        show_privacy(&browser);
    }
    if let Ok(mode) = std::env::var("LUMEN_BENCHMARK") {
        start_ten_tab_benchmark(
            Rc::clone(&browser),
            mode == "ten-tabs-discard",
            mode == "ten-tabs-return" || mode == "ten-tabs-return-live",
            mode == "ten-tabs-return-live",
            mode == "ten-tabs-close-nine",
            if mode == "one-tab" { 1 } else { 10 },
        );
    }
    event_loop.run(move |event, _, control_flow| {
        *control_flow =
            ControlFlow::WaitUntil(std::time::Instant::now() + Duration::from_millis(50));
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            cleanup_private_profile();
            *control_flow = ControlFlow::Exit;
        }
    });
}

fn start_https_check(browser: Rc<RefCell<Browser>>) {
    gtk::glib::timeout_add_local_once(Duration::from_millis(1200), move || {
        browser.borrow_mut().https_check_stage = 1;
        let target =
            std::env::var("LUMEN_HTTPS_URL").unwrap_or_else(|_| "https://example.com".to_string());
        browser.borrow().address.set_text(&target);
        navigate_from_address(&browser);
    });
}

fn configure_runtime() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args
        .iter()
        .any(|arg| arg == "--profile" || arg == "--private")
    {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .expect("HOME is required for the browsing profile");
        let state = home.join(".local/state/lumen-browser");
        let cache = home.join(".cache/lumen-browser");
        std::env::set_var("XDG_STATE_HOME", state);
        std::env::set_var("XDG_CACHE_HOME", cache);
        std::env::set_var("LUMEN_PREVIEW", "1");
        std::env::set_var("LUMEN_ENABLE_NETWORK", "1");
    }
    if args.iter().any(|arg| arg == "--private") {
        let root = std::env::temp_dir().join(format!("lumen-private-{}", std::process::id()));
        std::env::set_var("LUMEN_PRIVATE", "1");
        std::env::set_var("LUMEN_PRIVATE_ROOT", &root);
        std::env::set_var("XDG_STATE_HOME", root.join("state"));
        std::env::set_var("XDG_CACHE_HOME", root.join("cache"));
    }
    if args.iter().any(|arg| arg == "--local-fixtures") {
        std::env::remove_var("LUMEN_PREVIEW");
        std::env::remove_var("LUMEN_ENABLE_NETWORK");
    }
    if args.iter().any(|arg| arg == "--react-native") {
        std::env::set_var("LUMEN_REACT_NATIVE", "1");
    }
    if args.iter().any(|arg| arg == "--gtk-fallback") {
        std::env::remove_var("LUMEN_REACT_NATIVE");
    }
}

fn cleanup_private_profile() {
    if std::env::var_os("LUMEN_PRIVATE").is_some() {
        if let Some(root) = std::env::var_os("LUMEN_PRIVATE_ROOT") {
            let _ = std::fs::remove_dir_all(root);
        }
    }
}

fn startup_url() -> Option<String> {
    std::env::args()
        .skip(1)
        .find(|arg| !arg.starts_with('-'))
        .and_then(|arg| normalize_address(&arg, lumen_browser::DEFAULT_SEARCH_PROVIDER).ok())
        .filter(|url| allowed_navigation(url))
}

fn start_viewport_check(browser: Rc<RefCell<Browser>>) {
    gtk::glib::timeout_add_local_once(Duration::from_millis(1500), move || {
        report_active_viewport(&browser, "launch");
    });
}

fn report_active_viewport(browser: &Rc<RefCell<Browser>>, reason: &'static str) {
    with_active(browser, |tab| {
        if let Some(view) = tab.view.as_ref() {
            let allocation = view.webview().allocation();
            let content_allocation = browser.borrow().content.allocation();
            let _ = view.evaluate_script_with_callback(
                "JSON.stringify({width:window.innerWidth,height:window.innerHeight})",
                move |result| {
                    eprintln!(
                        "VIEWPORT_CHECK reason={} content={}x{} webview={}x{} page={}",
                        reason,
                        content_allocation.width(),
                        content_allocation.height(),
                        allocation.width(),
                        allocation.height(),
                        result
                    );
                },
            );
        }
    });
}

fn start_ten_tab_benchmark(
    browser: Rc<RefCell<Browser>>,
    discard: bool,
    measure_return: bool,
    return_live: bool,
    close_nine: bool,
    workload_count: usize,
) {
    gtk::glib::timeout_add_local_once(Duration::from_millis(1000), move || {
        let fixtures = (1..=workload_count)
            .map(|index| format!("workload-{index:02}.html"))
            .collect::<Vec<_>>();
        let first_url = fixture_url(&fixtures[0]);
        with_active(&browser, |tab| {
            if let Some(view) = tab.view.as_ref() {
                let _ = view.load_url(&first_url);
            }
        });
        for fixture in fixtures.iter().skip(1) {
            add_tab(&browser, fixture_url(fixture));
        }
        let app = Rc::clone(&browser);
        gtk::glib::timeout_add_local_once(Duration::from_millis(5000), move || {
            verify_benchmark_workload(
                app,
                discard,
                measure_return,
                return_live,
                close_nine,
                workload_count,
            );
        });
    });
}

fn verify_benchmark_workload(
    browser: Rc<RefCell<Browser>>,
    discard: bool,
    measure_return: bool,
    return_live: bool,
    close_nine: bool,
    workload_count: usize,
) {
    let results = Arc::new(Mutex::new(Vec::<String>::new()));
    let expected = (1..=workload_count)
        .map(|index| format!("workload-{index:02}"))
        .collect::<Vec<_>>();
    {
        let app = browser.borrow();
        for (tab, expected_id) in app.tabs.iter().zip(expected.iter()) {
            if let Some(view) = tab.view.as_ref() {
                let results_for_callback = Arc::clone(&results);
                let script = format!(
                    "JSON.stringify({{id:window.lumenFixtureId,complete:window.lumenWorkloadComplete===true,expected:'{expected_id}',width:innerWidth,height:innerHeight,dpr:devicePixelRatio}})"
                );
                let _ = view.evaluate_script_with_callback(&script, move |value| {
                    let normalized = serde_json::from_str::<String>(&value).unwrap_or(value);
                    results_for_callback.lock().unwrap().push(normalized);
                });
            }
        }
    }
    let attempts = Rc::new(std::cell::Cell::new(0_u8));
    gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
        let done = results.lock().unwrap().clone();
        if done.len() < expected.len() {
            let next = attempts.get().saturating_add(1);
            attempts.set(next);
            if next > 20 {
                eprintln!(
                    "BENCHMARK_INCOMPLETE completed={}/{}",
                    done.len(),
                    workload_count
                );
                std::process::exit(2);
            }
            return gtk::glib::ControlFlow::Continue;
        }
        let all_complete = expected.iter().all(|expected_id| {
            done.iter().any(|value| {
                value.contains("\"complete\":true")
                    && value.contains(&format!("\"expected\":\"{expected_id}\""))
            })
        });
        if all_complete {
            eprintln!("BENCHMARK_VIEWPORT sample={}", done[0]);
            finish_ten_tab_benchmark(
                Rc::clone(&browser),
                discard,
                measure_return,
                return_live,
                close_nine,
            );
            gtk::glib::ControlFlow::Break
        } else {
            eprintln!("BENCHMARK_INCOMPLETE completed=false");
            std::process::exit(2);
        }
    });
}

fn finish_ten_tab_benchmark(
    app: Rc<RefCell<Browser>>,
    discard: bool,
    measure_return: bool,
    return_live: bool,
    close_nine: bool,
) {
    let (live_before, total) = {
        let app = app.borrow();
        (
            app.tabs.iter().filter(|tab| tab.view.is_some()).count(),
            app.tabs.len(),
        )
    };
    eprintln!("BENCHMARK_READY total_tabs={total} live_views={live_before}");
    if discard {
        loop {
            let victim = {
                let app = app.borrow();
                app.tabs
                    .iter()
                    .find(|tab| tab.id != app.active_id.unwrap_or(0) && tab.view.is_some())
                    .map(|tab| tab.id)
            };
            let Some(victim) = victim else { break };
            discard_tab(&app, victim, "Benchmark discard");
        }
        let live_after = app
            .borrow()
            .tabs
            .iter()
            .filter(|tab| tab.view.is_some())
            .count();
        eprintln!("BENCHMARK_DISCARDED live_views={live_after}");
    }
    if close_nine {
        loop {
            let victim = {
                let app = app.borrow();
                if app.tabs.len() <= 1 {
                    None
                } else {
                    app.tabs
                        .iter()
                        .find(|tab| Some(tab.id) != app.active_id)
                        .map(|tab| tab.id)
                }
            };
            let Some(victim) = victim else { break };
            close_tab(&app, victim);
        }
        let app = app.borrow();
        eprintln!(
            "BENCHMARK_CLOSED live_views={} total_tabs={}",
            app.tabs.iter().filter(|tab| tab.view.is_some()).count(),
            app.tabs.len()
        );
    }
    if measure_return {
        let target = {
            let app = app.borrow();
            app.tabs
                .iter()
                .find(|tab| tab.id != app.active_id.unwrap_or(0))
                .map(|tab| tab.id)
                .expect("ten-tab return target")
        };
        if !return_live {
            discard_tab(&app, target, "Benchmark return discard");
        }
        let started = std::time::Instant::now();
        switch_tab(&app, target);
        let result = Arc::new(Mutex::new(None::<String>));
        gtk::glib::timeout_add_local(Duration::from_millis(25), move || {
            if result.lock().unwrap().is_none() {
                let result_for_callback = Arc::clone(&result);
                with_active(&app, |tab| {
                    if let Some(view) = tab.view.as_ref() {
                        let _ = view.evaluate_script_with_callback(
                            "(() => { const e=document.getElementById('draft'); if (!e || document.readyState !== 'complete') return JSON.stringify({ready:false}); e.value='probe'; e.dispatchEvent(new Event('input',{bubbles:true})); return JSON.stringify({ready:true,accepted:e.value==='probe'}); })()",
                            move |value| {
                                *result_for_callback.lock().unwrap() = Some(value);
                            },
                        );
                    }
                });
                return gtk::glib::ControlFlow::Continue;
            }
            let value = result.lock().unwrap().take().unwrap();
            let normalized = serde_json::from_str::<String>(&value).unwrap_or(value);
            if normalized.contains("\"accepted\":true") {
                eprintln!(
                    "BENCHMARK_RETURN latency_ms={:.3} discarded={}",
                    started.elapsed().as_secs_f64() * 1000.0,
                    !return_live
                );
                gtk::glib::ControlFlow::Break
            } else {
                gtk::glib::ControlFlow::Continue
            }
        });
    }
}

fn start_live_state_acceptance(browser: Rc<RefCell<Browser>>) {
    let phase = Rc::new(std::cell::Cell::new(0_u8));
    let page_b_id = Rc::new(std::cell::Cell::new(None::<u64>));
    let result_a = Arc::new(Mutex::new(None::<String>));
    let result_b = Arc::new(Mutex::new(None::<String>));
    gtk::glib::timeout_add_local(Duration::from_millis(1200), move || match phase.get() {
        0 => {
            with_active(&browser, |tab| {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script(
                            "document.getElementById('draft').value='A unsaved'; window.scrollTo(0,420); window.__lumenExpectedScroll=scrollY;",
                        );
                }
            });
            add_tab(&browser, fixture_url("page-b.html"));
            let id = browser.borrow().active_id.expect("new tab is active");
            page_b_id.set(Some(id));
            phase.set(1);
            gtk::glib::ControlFlow::Continue
        }
        1 => {
            with_active(&browser, |tab| {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script(
                            "document.getElementById('draft').value='B unsaved'; window.scrollTo(0,240); window.__lumenExpectedScroll=scrollY;",
                        );
                }
            });
            let a_id = browser.borrow().tabs.first().map(|tab| tab.id).unwrap();
            switch_tab(&browser, a_id);
            phase.set(2);
            gtk::glib::ControlFlow::Continue
        }
        2 => {
            let result_a_for_callback = Arc::clone(&result_a);
            with_active(&browser, |tab| {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script_with_callback(
                            "JSON.stringify({draft:document.getElementById('draft').value,scroll:scrollY,expectedScroll:window.__lumenExpectedScroll,counter:Number(document.getElementById('counter').textContent)})",
                            move |result| {
                                *result_a_for_callback.lock().unwrap() = Some(result);
                            },
                        );
                }
            });
            phase.set(3);
            gtk::glib::ControlFlow::Continue
        }
        3 => {
            let Some(result) = result_a.lock().unwrap().take() else {
                return gtk::glib::ControlFlow::Continue;
            };
            println!("ACCEPTANCE_A={result}");
            let normalized =
                serde_json::from_str::<String>(&result).unwrap_or_else(|_| result.clone());
            let parsed = serde_json::from_str::<serde_json::Value>(&normalized).ok();
            let ok = parsed.as_ref().is_some_and(|value| {
                value.get("draft").and_then(serde_json::Value::as_str) == Some("A unsaved")
                    && value
                        .get("counter")
                        .and_then(serde_json::Value::as_u64)
                        .is_some()
                    && value
                        .get("scroll")
                        .and_then(serde_json::Value::as_i64)
                        .is_some_and(|scroll| {
                            scroll > 0
                                && value
                                    .get("expectedScroll")
                                    .and_then(serde_json::Value::as_i64)
                                    == Some(scroll)
                        })
            });
            if !ok {
                eprintln!("live-state acceptance failed for page A");
                std::process::exit(1);
            }
            switch_tab(&browser, page_b_id.get().expect("page B id"));
            phase.set(4);
            gtk::glib::ControlFlow::Continue
        }
        4 => {
            let result_b_for_callback = Arc::clone(&result_b);
            with_active(&browser, |tab| {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script_with_callback(
                        "JSON.stringify({draft:document.getElementById('draft').value,scroll:scrollY,expectedScroll:window.__lumenExpectedScroll,counter:Number(document.getElementById('counter').textContent)})",
                        move |result| {
                            *result_b_for_callback.lock().unwrap() = Some(result);
                        },
                    );
                }
            });
            phase.set(5);
            gtk::glib::ControlFlow::Continue
        }
        5 => {
            let Some(result) = result_b.lock().unwrap().take() else {
                return gtk::glib::ControlFlow::Continue;
            };
            println!("ACCEPTANCE_B={result}");
            let normalized =
                serde_json::from_str::<String>(&result).unwrap_or_else(|_| result.clone());
            let parsed = serde_json::from_str::<serde_json::Value>(&normalized).ok();
            let ok = parsed.as_ref().is_some_and(|value| {
                value.get("draft").and_then(serde_json::Value::as_str) == Some("B unsaved")
                    && value
                        .get("counter")
                        .and_then(serde_json::Value::as_u64)
                        .is_some()
                    && value
                        .get("scroll")
                        .and_then(serde_json::Value::as_i64)
                        .is_some_and(|scroll| {
                            scroll > 0
                                && value
                                    .get("expectedScroll")
                                    .and_then(serde_json::Value::as_i64)
                                    == Some(scroll)
                        })
            });
            std::process::exit(if ok { 0 } else { 1 });
        }
        _ => gtk::glib::ControlFlow::Break,
    });
}

fn wire_chrome(
    browser: &Rc<RefCell<Browser>>,
    back: gtk::Button,
    forward: gtk::Button,
    reload: gtk::Button,
    go: gtk::Button,
    new_tab: gtk::Button,
    privacy_button: gtk::Button,
    menu_button: gtk::Button,
) {
    let app = Rc::clone(browser);
    back.connect_clicked(move |_| {
        let active = app.borrow().active_id;
        if let Some(view) = active.and_then(|id| native_view_for_tab(&app, id)) {
            view.go_back();
        }
    });
    let app = Rc::clone(browser);
    forward.connect_clicked(move |_| {
        let active = app.borrow().active_id;
        if let Some(view) = active.and_then(|id| native_view_for_tab(&app, id)) {
            view.go_forward();
        }
    });
    let app = Rc::clone(browser);
    reload.connect_clicked(move |_| {
        let active = app.borrow().active_id;
        if let Some(id) = active {
            mark_tab_loading(&app, id);
            if let Some(view) = native_view_for_tab(&app, id) {
                view.reload();
            }
        }
    });
    let app = Rc::clone(browser);
    go.connect_clicked(move |_| navigate_from_address(&app));
    let app = Rc::clone(browser);
    browser
        .borrow()
        .address
        .connect_activate(move |_| navigate_from_address(&app));
    let app = Rc::clone(browser);
    new_tab.connect_clicked(move |_| add_tab(&app, new_tab_url(&app)));
    let app = Rc::clone(browser);
    privacy_button.connect_clicked(move |_| show_privacy(&app));
    let app = Rc::clone(browser);
    menu_button.connect_clicked(move |button| show_main_menu(&app, button));
}

fn show_main_menu(browser: &Rc<RefCell<Browser>>, _anchor: &gtk::Button) {
    let menu = gtk::Menu::new();
    let bookmarks = gtk::MenuItem::with_label("Bookmarks");
    let history = gtk::MenuItem::with_label("History");
    let private = gtk::MenuItem::with_label("New private window");
    let settings = gtk::MenuItem::with_label("Settings");
    let about = gtk::MenuItem::with_label("About");
    let discard = gtk::MenuItem::with_label("Discard inactive tab");
    let search_tabs = gtk::MenuItem::with_label("Search Tabs  Ctrl+Shift+A");
    let downloads = gtk::MenuItem::with_label("Downloads");
    let close = gtk::MenuItem::with_label("Close tab  Ctrl+W");
    let reopen = gtk::MenuItem::with_label("Reopen closed tab  Ctrl+Shift+T");
    reopen.set_sensitive(!browser.borrow().closed_tabs.is_empty());
    for item in [
        &bookmarks,
        &history,
        &private,
        &settings,
        &about,
        &search_tabs,
        &downloads,
        &discard,
        &close,
        &reopen,
    ] {
        menu.append(item);
    }
    let app = Rc::clone(browser);
    bookmarks.connect_activate(move |_| show_bookmarks(&app));
    let app = Rc::clone(browser);
    history.connect_activate(move |_| show_history(&app));
    private.connect_activate(|_| open_private_window());
    let app = Rc::clone(browser);
    settings.connect_activate(move |_| open_settings(&app));
    about.connect_activate(|_| show_about());
    let app = Rc::clone(browser);
    search_tabs.connect_activate(move |_| open_tab_search(&app));
    let app = Rc::clone(browser);
    downloads.connect_activate(move |_| show_downloads(&app));
    let app = Rc::clone(browser);
    discard.connect_activate(move |_| discard_oldest_background(&app));
    let app = Rc::clone(browser);
    close.connect_activate(move |_| {
        close_active_tab(&app);
    });
    let app = Rc::clone(browser);
    reopen.connect_activate(move |_| reopen_closed_tab(&app));
    menu.show_all();
    menu.popup_easy(0, gtk::current_event_time());
}

fn handle_shortcut(
    browser: &Rc<RefCell<Browser>>,
    address: &gtk::Entry,
    event: &gtk::gdk::EventKey,
) -> gtk::glib::Propagation {
    let state = event.state();
    let key = event
        .keyval()
        .name()
        .map(|name| name.to_ascii_lowercase())
        .unwrap_or_default();
    let prefs = {
        let app = browser.borrow();
        (
            app.preferences.shortcut_focus_address.clone(),
            app.preferences.shortcut_new_tab.clone(),
            app.preferences.shortcut_close_tab.clone(),
        )
    };
    if native_shortcut_matches(event, &prefs.0) {
        address.grab_focus();
        address.select_region(0, -1);
        return gtk::glib::Propagation::Stop;
    }
    if native_shortcut_matches(event, &prefs.1) {
        add_tab(browser, new_tab_url(browser));
        return gtk::glib::Propagation::Stop;
    }
    if native_shortcut_matches(event, &prefs.2) {
        close_active_tab(browser);
        return gtk::glib::Propagation::Stop;
    }
    if !state.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
        return gtk::glib::Propagation::Proceed;
    }
    match (
        key.as_str(),
        state.contains(gtk::gdk::ModifierType::SHIFT_MASK),
    ) {
        ("f", false) => open_find(browser),
        ("comma", false) => open_settings(browser),
        ("a", true) => open_tab_search(browser),
        ("r", false) => {
            let active_id = { browser.borrow().active_id };
            if let Some(id) = active_id {
                mark_tab_loading(browser, id);
                if let Some(view) = native_view_for_tab(browser, id) {
                    view.reload();
                }
            }
        }
        ("d", false) => toggle_bookmark(browser),
        ("t", true) => reopen_closed_tab(browser),
        ("tab" | "iso_left_tab", shift) => cycle_tab(browser, !shift),
        _ => return gtk::glib::Propagation::Proceed,
    }
    gtk::glib::Propagation::Stop
}

fn native_shortcut_matches(event: &gtk::gdk::EventKey, shortcut: &str) -> bool {
    let parts: Vec<_> = shortcut.split('+').collect();
    let state = event.state();
    let key = event.keyval().name().unwrap_or_default();
    let wants_ctrl = parts.iter().any(|part| part.eq_ignore_ascii_case("ctrl"));
    let wants_alt = parts.iter().any(|part| part.eq_ignore_ascii_case("alt"));
    let wants_shift = parts.iter().any(|part| part.eq_ignore_ascii_case("shift"));
    let modifiers_match = wants_ctrl == state.contains(gtk::gdk::ModifierType::CONTROL_MASK)
        && wants_alt == state.contains(gtk::gdk::ModifierType::MOD1_MASK)
        && wants_shift == state.contains(gtk::gdk::ModifierType::SHIFT_MASK);
    modifiers_match && parts.last().is_some_and(|key_part| key_part.eq_ignore_ascii_case(&key))
}

fn cycle_tab(browser: &Rc<RefCell<Browser>>, forward: bool) {
    let (ids, active) = {
        let app = browser.borrow();
        (
            app.tabs.iter().map(|tab| tab.id).collect::<Vec<_>>(),
            app.active_id,
        )
    };
    if ids.len() < 2 {
        return;
    }
    let index = ids.iter().position(|id| Some(*id) == active).unwrap_or(0);
    let next = if forward {
        (index + 1) % ids.len()
    } else {
        (index + ids.len() - 1) % ids.len()
    };
    switch_tab(browser, ids[next]);
}

fn open_tab_search(browser: &Rc<RefCell<Browser>>) {
    if browser.borrow().tab_search_ui.is_none() {
        let anchor = {
            let app = browser.borrow();
            app.tab_search_anchor
                .clone()
                .unwrap_or_else(|| app.tab_bar.clone().upcast())
        };
        let popover = gtk::Popover::new(Some(&anchor));
        popover.set_position(gtk::PositionType::Bottom);
        popover.set_size_request(420, -1);
        popover.set_border_width(8);

        let content = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let entry = gtk::Entry::new();
        entry.set_placeholder_text(Some("Search open tabs"));
        if let Some(accessible) = entry.accessible() {
            accessible.set_name("Search open tabs");
        }
        let results = gtk::ListBox::new();
        results.set_selection_mode(gtk::SelectionMode::Single);
        results.set_activate_on_single_click(true);
        results.set_size_request(400, 280);
        let scroll = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
        scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        scroll.add(&results);
        content.pack_start(&entry, false, false, 0);
        content.pack_start(&scroll, true, true, 0);
        popover.add(&content);

        let ui = TabSearchUi {
            popover: popover.clone(),
            entry: entry.clone(),
            results: results.clone(),
        };
        browser.borrow_mut().tab_search_ui = Some(ui.clone());

        let app = Rc::clone(browser);
        entry.connect_changed(move |_| refresh_tab_search(&app));
        let app = Rc::clone(browser);
        results.connect_row_activated(move |_, row| activate_tab_search_result(&app, row));
        let app = Rc::clone(browser);
        entry.connect_key_press_event(move |_, event| {
            let key = event.keyval().name().unwrap_or_default();
            match key.as_str() {
                "Escape" => {
                    if let Some(ui) = app.borrow().tab_search_ui.as_ref() {
                        ui.popover.popdown();
                    }
                    gtk::glib::Propagation::Stop
                }
                "Down" | "Up" => {
                    let ui = app.borrow().tab_search_ui.clone();
                    if let Some(ui) = ui {
                        let row_count = ui.results.children().len() as i32;
                        if row_count > 0 {
                            let current = ui.results.selected_row().map(|row| row.index());
                            let next = match (key.as_str(), current) {
                                ("Down", Some(index)) => (index + 1).rem_euclid(row_count),
                                ("Up", Some(index)) => (index - 1).rem_euclid(row_count),
                                ("Up", None) => row_count - 1,
                                (_, Some(index)) => index,
                                (_, None) => 0,
                            };
                            if let Some(row) = ui.results.row_at_index(next) {
                                ui.results.select_row(Some(&row));
                            }
                        }
                    }
                    gtk::glib::Propagation::Stop
                }
                "Return" | "KP_Enter" => {
                    let row = app
                        .borrow()
                        .tab_search_ui
                        .as_ref()
                        .and_then(|ui| ui.results.selected_row());
                    if let Some(row) = row {
                        activate_tab_search_result(&app, &row);
                    }
                    gtk::glib::Propagation::Stop
                }
                _ => gtk::glib::Propagation::Proceed,
            }
        });
        let weak = Rc::downgrade(browser);
        popover.connect_closed(move |_| {
            if let Some(app) = weak.upgrade() {
                focus_active_page(&app);
            }
        });
    }

    let search_ui = browser.borrow().tab_search_ui.clone();
    if let Some(ui) = search_ui {
        ui.entry.set_text("");
        refresh_tab_search(browser);
        ui.popover.show_all();
        ui.entry.grab_focus();
    }
}

fn refresh_tab_search(browser: &Rc<RefCell<Browser>>) {
    let (query, ui, tabs) = {
        let app = browser.borrow();
        let Some(ui) = app.tab_search_ui.clone() else {
            return;
        };
        (
            ui.entry.text().to_string().to_lowercase(),
            ui,
            app.tabs
                .iter()
                .map(|tab| (tab.state.id, tab.state.title.clone(), tab.state.url.clone()))
                .collect::<Vec<_>>(),
        )
    };
    for child in ui.results.children() {
        ui.results.remove(&child);
    }
    let mut first_row = None;
    for (id, title, url) in tabs.into_iter().filter(|(_, title, url)| {
        query.is_empty()
            || title.to_lowercase().contains(&query)
            || url.to_lowercase().contains(&query)
    }) {
        let row = gtk::ListBoxRow::new();
        row.set_widget_name(&format!("tab-search-{id}"));
        let label = gtk::Label::new(Some(&format!("{title}\n{url}")));
        label.set_xalign(0.0);
        label.set_line_wrap(false);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        label.set_lines(2);
        row.add(&label);
        ui.results.add(&row);
        if first_row.is_none() {
            first_row = Some(row.clone());
        }
    }
    if let Some(row) = first_row {
        ui.results.select_row(Some(&row));
    } else {
        let row = gtk::ListBoxRow::new();
        row.set_selectable(false);
        row.set_activatable(false);
        row.add(&gtk::Label::new(Some("No matching tabs")));
        ui.results.add(&row);
    }
    ui.results.show_all();
}

fn activate_tab_search_result(browser: &Rc<RefCell<Browser>>, row: &gtk::ListBoxRow) {
    let Some(id) = row
        .widget_name()
        .strip_prefix("tab-search-")
        .and_then(|id| id.parse::<u64>().ok())
    else {
        return;
    };
    let search_ui = browser.borrow().tab_search_ui.clone();
    if let Some(ui) = search_ui {
        ui.popover.popdown();
    }
    switch_tab(browser, id);
    notify_shell(browser);
}

fn open_find(browser: &Rc<RefCell<Browser>>) {
    let ui = browser.borrow().find_ui.clone();
    let Some(ui) = ui else { return };
    ui.active_tab.set(browser.borrow().active_id);
    ui.host.show_all();
    ui.entry.set_text("");
    ui.count.set_text("0 matches");
    ui.entry.grab_focus();
}

fn close_find(browser: &Rc<RefCell<Browser>>) {
    let ui = {
        let app = browser.borrow();
        app.find_ui.clone()
    };
    if let Some(ui) = ui {
        ui.host.hide();
        ui.active_tab.set(None);
    }
    let controller = {
        let app = browser.borrow();
        app.active_id
            .and_then(|id| app.tabs.iter().find(|tab| tab.id == id))
            .and_then(|tab| tab.view.as_ref())
            .and_then(webkit_find_controller)
    };
    if let Some(controller) = controller {
        controller.search_finish();
    }
    focus_active_page(browser);
    browser.borrow_mut().chrome_focused = false;
}

fn perform_find(browser: &Rc<RefCell<Browser>>, previous: bool) {
    let (query, active, ui) = {
        let app = browser.borrow();
        let Some(ui) = app.find_ui.clone() else {
            return;
        };
        (ui.entry.text().to_string(), app.active_id, ui)
    };
    let Some(id) = active else { return };
    ui.active_tab.set(Some(id));
    let controller = {
        let app = browser.borrow();
        let Some(tab) = app.tabs.iter().find(|tab| tab.id == id) else {
            return;
        };
        let Some(view) = tab.view.as_ref() else {
            return;
        };
        let Some(controller) = webkit_find_controller(view) else {
            ui.count.set_text("Unavailable");
            return;
        };
        controller
    };
    let trimmed = query.trim();
    if trimmed.is_empty() {
        controller.search_finish();
        ui.count.set_text("0 matches");
        return;
    }
    let options = webkit_ffi::WEBKIT_FIND_OPTIONS_CASE_INSENSITIVE
        | webkit_ffi::WEBKIT_FIND_OPTIONS_WRAP_AROUND;
    if previous {
        controller.search_previous();
    } else if controller.search_text().as_deref() == Some(trimmed) {
        controller.search_next();
    } else {
        controller.search(trimmed, options, 10_000);
    }
    ui.count.set_text("Searching…");
    let should_connect = browser.borrow_mut().find_connected.insert(id);
    if should_connect {
        let weak = Rc::downgrade(browser);
        let count_label = ui.count.clone();
        let active_tab = ui.active_tab.clone();
        controller.connect_counted_matches(move |_, matches| {
            if let Some(app) = weak.upgrade() {
                if app.borrow().active_id == active_tab.get() {
                    let message = if matches == 0 {
                        "No matches".to_string()
                    } else {
                        format!("{matches} matches")
                    };
                    count_label.set_text(&message);
                }
            }
        });
    }
    controller.count_matches(trimmed, options, 10_000);
}

fn webkit_find_controller(view: &WebView) -> Option<webkit2gtk::FindController> {
    view.webview()
        .downcast::<webkit2gtk::WebView>()
        .ok()
        .and_then(|view| view.find_controller())
}

fn toggle_bookmark(browser: &Rc<RefCell<Browser>>) {
    let (url, title) = {
        let app = browser.borrow();
        let Some(id) = app.active_id else { return };
        let Some(tab) = app.tabs.iter().find(|tab| tab.id == id) else {
            return;
        };
        (tab.state.url.clone(), tab.state.title.clone())
    };
    if url.is_empty() {
        return;
    }
    let mut app = browser.borrow_mut();
    if let Some(index) = app
        .bookmarks
        .iter()
        .position(|bookmark| bookmark.url == url)
    {
        app.bookmarks.remove(index);
        app.status.set_text("Bookmark removed");
    } else {
        let added_at = app.bookmarks.len() as u64 + 1;
        app.bookmarks.push(Bookmark {
            title,
            url,
            added_at,
        });
        app.status.set_text("Bookmarked");
    }
    persist_session(&app);
    drop(app);
    reload_home_tabs(browser);
}

fn reopen_closed_tab(browser: &Rc<RefCell<Browser>>) {
    let Some(closed) = browser.borrow_mut().closed_tabs.pop() else {
        browser.borrow().status.set_text("No closed tab to reopen");
        return;
    };
    let url = closed.url.clone();
    add_tab(browser, url);
    {
        let mut app = browser.borrow_mut();
        let id = app.active_id;
        let restored_state = app
            .tabs
            .iter_mut()
            .find(|tab| Some(tab.id) == id)
            .map(|tab| {
                tab.state.title = closed.title;
                tab.state.pinned = closed.pinned;
                tab.state.group = closed.group;
                (tab.id, tab.state.clone())
            });
        if let Some((id, state)) = restored_state {
            if let Some(saved) = app.session.tabs.iter_mut().find(|saved| saved.id == id) {
                *saved = state;
            }
        }
        persist_session(&app);
    }
    notify_shell(browser);
    browser.borrow().status.set_text("Reopened closed tab");
}

fn save_named_session(browser: &Rc<RefCell<Browser>>, requested_name: &str) {
    let name = requested_name.trim();
    if name.is_empty() || name.chars().count() > 40 || name.chars().any(char::is_control) { return; }
    let mut app = browser.borrow_mut();
    let tabs = app.tabs.iter().map(|tab| ClosedTabEntry {
        title: tab.state.title.clone(),
        url: tab.state.url.clone(),
        pinned: tab.state.pinned,
        group: tab.state.group.clone(),
    }).collect::<Vec<_>>();
    if tabs.is_empty() { return; }
    if let Some(existing) = app.named_sessions.iter_mut().find(|session| session.name == name) {
        existing.tabs = tabs;
    } else {
        if app.named_sessions.len() >= 20 { app.named_sessions.remove(0); }
        app.named_sessions.push(NamedSession { name: name.to_string(), tabs });
    }
    persist_session(&app);
    drop(app);
    notify_shell(browser);
}

fn restore_named_session(browser: &Rc<RefCell<Browser>>, name: &str) {
    let tabs = browser.borrow().named_sessions.iter()
        .find(|session| session.name == name)
        .map(|session| session.tabs.clone()).unwrap_or_default();
    for saved in tabs.into_iter().filter(|tab| allowed_navigation(&tab.url)) {
        add_tab(browser, saved.url.clone());
        let mut app = browser.borrow_mut();
        let Some(id) = app.active_id else { continue };
        if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.state.title = saved.title.clone();
            tab.state.pinned = saved.pinned;
            tab.state.group = saved.group.clone();
        }
        if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.title = saved.title;
            tab.pinned = saved.pinned;
            tab.group = saved.group;
        }
        persist_session(&app);
    }
    notify_shell(browser);
}

fn delete_named_session(browser: &Rc<RefCell<Browser>>, name: &str) {
    let mut app = browser.borrow_mut();
    app.named_sessions.retain(|session| session.name != name);
    persist_session(&app);
    drop(app);
    notify_shell(browser);
}

fn set_site_permission(browser: &Rc<RefCell<Browser>>, site: &str, permission: &str, allowed: bool) {
    if !matches!(permission, "camera" | "microphone" | "location" | "notifications") { return; }
    let mut app = browser.borrow_mut();
    if active_site_from_browser(&app).as_deref() != Some(site) { return; }
    if let Some(existing) = app.site_permissions.iter_mut().find(|item| item.site == site && item.permission == permission) {
        existing.allowed = allowed;
    } else {
        app.site_permissions.push(SitePermission { site: site.to_string(), permission: permission.to_string(), allowed });
    }
    persist_session(&app);
    drop(app);
    notify_shell(browser);
}

fn apply_browser_gesture(browser: &Rc<RefCell<Browser>>, direction: &str) {
    let action = {
        let app = browser.borrow();
        match direction {
            "left" => app.preferences.gesture_left.clone(),
            "right" => app.preferences.gesture_right.clone(),
            "up" => app.preferences.gesture_up.clone(),
            "down" => app.preferences.gesture_down.clone(),
            _ => return,
        }
    };
    let active = browser.borrow().active_id;
    match action.as_str() {
        "back" => if let Some(id) = active.and_then(|id| native_view_for_tab(browser, id).map(|_| id)) {
            if let Some(view) = native_view_for_tab(browser, id) { view.go_back(); }
        },
        "forward" => if let Some(id) = active.and_then(|id| native_view_for_tab(browser, id).map(|_| id)) {
            if let Some(view) = native_view_for_tab(browser, id) { view.go_forward(); }
        },
        "reload" => if let Some(id) = active { mark_tab_loading(browser, id); if let Some(view) = native_view_for_tab(browser, id) { view.reload(); } },
        "newTab" => add_tab(browser, new_tab_url(browser)),
        "closeTab" => if let Some(id) = active { close_tab(browser, id); },
        "restoreClosedTab" => reopen_closed_tab(browser),
        _ => {}
    }
}

fn gesture_ipc_token() -> String {
    let mut bytes = [0_u8; 16];
    let mut random = std::fs::File::open("/dev/urandom").expect("system random source");
    std::io::Read::read_exact(&mut random, &mut bytes).expect("read gesture token");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn valid_keyboard_shortcut(value: &str) -> bool {
    let parts: Vec<_> = value.split('+').collect();
    if !(2..=3).contains(&parts.len()) || value.len() > 32 {
        return false;
    }
    let has_primary = parts[..parts.len() - 1]
        .iter()
        .any(|modifier| matches!(*modifier, "Ctrl" | "Alt"));
    let valid_modifiers = parts[..parts.len() - 1]
        .iter()
        .all(|modifier| matches!(*modifier, "Ctrl" | "Alt" | "Shift"));
    let key = parts[parts.len() - 1];
    has_primary && valid_modifiers && !key.is_empty() && key.chars().all(|ch| ch.is_ascii_alphanumeric())
}

fn show_bookmarks(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "bookmarks".into();
    open_page_panel(browser);
}

#[allow(dead_code)]
fn show_bookmarks_window(browser: &Rc<RefCell<Browser>>) {
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Lumen Bookmarks");
    window.set_default_size(620, 420);
    let list = gtk::Box::new(gtk::Orientation::Vertical, 6);
    list.set_margin_top(12);
    list.set_margin_bottom(12);
    list.set_margin_start(12);
    list.set_margin_end(12);
    let bookmarks = browser.borrow().bookmarks.clone();
    if bookmarks.is_empty() {
        list.pack_start(
            &gtk::Label::new(Some("No bookmarks yet. Press Ctrl+D on a page.")),
            false,
            false,
            0,
        );
    }
    for bookmark in bookmarks {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let open = gtk::Button::with_label(&format!("{} — {}", bookmark.title, bookmark.url));
        open.set_hexpand(true);
        let remove = gtk::Button::with_label("Remove");
        let app = Rc::clone(browser);
        let url = bookmark.url.clone();
        open.connect_clicked(move |_| add_tab(&app, url.clone()));
        let app = Rc::clone(browser);
        let url = bookmark.url.clone();
        let window_for_remove = window.clone();
        remove.connect_clicked(move |_| {
            let mut app = app.borrow_mut();
            app.bookmarks.retain(|item| item.url != url);
            persist_session(&app);
            window_for_remove.close();
        });
        row.pack_start(&open, true, true, 0);
        row.pack_start(&remove, false, false, 0);
        list.pack_start(&row, false, false, 0);
    }
    window.add(&list);
    window.show_all();
}

fn show_history(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "history".into();
    open_page_panel(browser);
}

#[allow(dead_code)]
fn show_history_window(browser: &Rc<RefCell<Browser>>) {
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Lumen History");
    window.set_default_size(700, 520);
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 6);
    outer.set_margin_top(12);
    outer.set_margin_bottom(12);
    outer.set_margin_start(12);
    outer.set_margin_end(12);
    let search = gtk::Entry::new();
    search.set_placeholder_text(Some("Search history"));
    let list = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let mut rows = Vec::new();
    for item in browser.borrow().history.iter().rev().cloned() {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let button = gtk::Button::with_label(&format!("{} — {}", item.title, item.url));
        button.set_hexpand(true);
        let app = Rc::clone(browser);
        let url = item.url.clone();
        button.connect_clicked(move |_| add_tab(&app, url.clone()));
        row.pack_start(&button, true, true, 0);
        let widget: gtk::Widget = row.clone().upcast();
        rows.push((
            widget,
            format!("{} {}", item.title, item.url).to_ascii_lowercase(),
        ));
        list.pack_start(&row, false, false, 0);
    }
    let rows_for_filter = rows;
    search.connect_changed(move |entry| {
        let query = entry.text().to_ascii_lowercase();
        for (row, text) in &rows_for_filter {
            row.set_visible(query.is_empty() || text.contains(&query));
        }
    });
    let clear = gtk::Button::with_label("Clear history");
    let app = Rc::clone(browser);
    let window_for_clear = window.clone();
    clear.connect_clicked(move |_| {
        let mut app = app.borrow_mut();
        app.history.clear();
        persist_session(&app);
        window_for_clear.close();
    });
    outer.pack_start(&search, false, false, 0);
    outer.pack_start(&list, true, true, 0);
    outer.pack_start(&clear, false, false, 0);
    window.add(&outer);
    window.show_all();
}

fn show_settings(browser: &Rc<RefCell<Browser>>) {
    if let Some(existing) = browser.borrow().settings_window.clone() {
        existing.present();
        return;
    }
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Lumen Settings");
    window.set_default_size(680, 520);
    let box_ = gtk::Box::new(gtk::Orientation::Vertical, 8);
    box_.set_margin_top(12);
    box_.set_margin_bottom(12);
    box_.set_margin_start(12);
    box_.set_margin_end(12);
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some(
        "Search settings: zoom, camera, startup, sleeping tabs…",
    ));
    box_.pack_start(&search, false, false, 0);
    let mut searchable = Vec::<(gtk::Widget, String)>::new();

    let provider_section = gtk::Box::new(gtk::Orientation::Vertical, 4);
    provider_section.pack_start(
        &gtk::Label::new(Some("Search and address bar — provider URL (use {query})")),
        false,
        false,
        0,
    );
    let provider = gtk::Entry::new();
    provider.set_text(&browser.borrow().search_provider);
    let save = gtk::Button::with_label("Save");
    let restore = gtk::Button::with_label("Restore defaults");
    let theme_label = gtk::Label::new(Some("Lumen theme:"));
    let theme_buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let system_theme = gtk::Button::with_label("System");
    let light_theme = gtk::Button::with_label("Light");
    let dark_theme = gtk::Button::with_label("Dark");
    theme_buttons.pack_start(&system_theme, false, false, 0);
    theme_buttons.pack_start(&light_theme, false, false, 0);
    theme_buttons.pack_start(&dark_theme, false, false, 0);
    system_theme.connect_clicked(|_| set_chrome_system_theme());
    light_theme.connect_clicked(|_| set_chrome_theme(false));
    dark_theme.connect_clicked(|_| set_chrome_theme(true));
    let app = Rc::clone(browser);
    let window_for_save = window.clone();
    let provider_for_save = provider.clone();
    save.connect_clicked(move |_| {
        let value = provider_for_save.text().to_string();
        if !value.contains("{query}") {
            app.borrow()
                .status
                .set_text("Search provider must contain {query}");
            return;
        }
        let mut app = app.borrow_mut();
        app.search_provider = value;
        persist_session(&app);
        app.status.set_text("Search provider saved");
        window_for_save.close();
    });
    let app = Rc::clone(browser);
    let window_for_restore = window.clone();
    restore.connect_clicked(move |_| {
        let mut app = app.borrow_mut();
        app.preferences = Preferences::default();
        set_chrome_theme(false);
        if let Some(id) = app.active_id {
            if let Some(tab) = app.tabs.iter().find(|tab| tab.id == id) {
                if let Some(view) = tab.view.as_ref() {
                    view.webview().set_zoom_level(1.0);
                }
            }
        }
        persist_session(&app);
        app.status.set_text("Settings restored to defaults");
        window_for_restore.close();
    });
    provider_section.pack_start(&provider, false, false, 0);
    provider_section.pack_start(&save, false, false, 0);
    provider_section.pack_start(&theme_label, false, false, 0);
    provider_section.pack_start(&theme_buttons, false, false, 0);
    provider_section.pack_start(&restore, false, false, 0);
    box_.pack_start(&provider_section, false, false, 0);
    searchable.push((
        provider_section.clone().upcast(),
        "search address provider suggestions".into(),
    ));

    let zoom_section = gtk::Box::new(gtk::Orientation::Vertical, 4);
    zoom_section.pack_start(
        &gtk::Label::new(Some("Appearance and accessibility — default page zoom")),
        false,
        false,
        0,
    );
    let zoom_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let zoom_value = gtk::Label::new(None);
    let default_zoom = browser.borrow().preferences.default_zoom;
    zoom_value.set_text(&format!("{:.0}%", default_zoom * 100.0));
    let zoom_out = gtk::Button::with_label("−");
    let zoom_in = gtk::Button::with_label("+");
    let app = Rc::clone(browser);
    let zoom_value_for_out = zoom_value.clone();
    zoom_out.connect_clicked(move |_| {
        change_default_zoom(&app, -0.1, &zoom_value_for_out);
    });
    let app = Rc::clone(browser);
    let zoom_value_for_in = zoom_value.clone();
    zoom_in.connect_clicked(move |_| {
        change_default_zoom(&app, 0.1, &zoom_value_for_in);
    });
    let site_zoom = gtk::Button::with_label("Set current site override");
    let app = Rc::clone(browser);
    site_zoom.connect_clicked(move |_| set_current_site_zoom(&app));
    zoom_row.pack_start(&zoom_out, false, false, 0);
    zoom_row.pack_start(&zoom_value, false, false, 0);
    zoom_row.pack_start(&zoom_in, false, false, 0);
    zoom_row.pack_start(&site_zoom, false, false, 0);
    zoom_section.pack_start(&zoom_row, false, false, 0);
    box_.pack_start(&zoom_section, false, false, 0);
    searchable.push((
        zoom_section.clone().upcast(),
        "appearance accessibility zoom minimum font size reduced motion".into(),
    ));

    for (title, keywords) in [
        (
            "General and startup",
            "general startup home page new tab previous session",
        ),
        (
            "Tabs and navigation",
            "tabs navigation foreground background pinned groups",
        ),
        (
            "Privacy and site data",
            "privacy tracking protection cookies storage history clear",
        ),
        (
            "Site permissions",
            "camera microphone location notifications permissions",
        ),
        ("Downloads", "downloads destination progress cancellation"),
        (
            "Memory Saver",
            "sleeping tabs memory saver reclaim active exception",
        ),
        (
            "System and About",
            "system about WebKitGTK sandbox DNS proxy updates",
        ),
    ] {
        let section = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let label = gtk::Label::new(Some(&format!(
            "{title} — available controls are listed in the feature matrix"
        )));
        label.set_xalign(0.0);
        section.pack_start(&label, false, false, 0);
        box_.pack_start(&section, false, false, 0);
        searchable.push((section.upcast(), keywords.into()));
    }
    let privacy = gtk::Button::with_label("Open Privacy & Security");
    let app = Rc::clone(browser);
    privacy.connect_clicked(move |_| show_privacy(&app));
    box_.pack_start(&privacy, false, false, 0);
    let about = gtk::Button::with_label("Open About");
    about.connect_clicked(|_| show_about());
    box_.pack_start(&about, false, false, 0);
    let searchable_for_filter = searchable;
    search.connect_search_changed(move |entry| {
        let query = entry.text().to_ascii_lowercase();
        for (widget, keywords) in &searchable_for_filter {
            widget.set_visible(query.is_empty() || keywords.contains(&query));
        }
    });
    browser.borrow_mut().settings_window = Some(window.clone());
    let app = Rc::clone(browser);
    window.connect_destroy(move |_| {
        app.borrow_mut().settings_window = None;
    });
    window.add(&box_);
    window.show_all();
}

fn change_default_zoom(browser: &Rc<RefCell<Browser>>, delta: f64, label: &gtk::Label) {
    let mut app = browser.borrow_mut();
    app.preferences.default_zoom = (app.preferences.default_zoom + delta).clamp(0.5, 3.0);
    let value = app.preferences.default_zoom;
    label.set_text(&format!("{:.0}%", value * 100.0));
    if let Some(id) = app.active_id {
        if let Some(tab) = app.tabs.iter().find(|tab| tab.id == id) {
            if let Some(view) = tab.view.as_ref() {
                view.webview().set_zoom_level(value);
            }
        }
    }
    app.status
        .set_text("Default zoom applied immediately; saved to profile");
    persist_session(&app);
}

fn set_current_site_zoom(browser: &Rc<RefCell<Browser>>) {
    let mut app = browser.borrow_mut();
    let Some(id) = app.active_id else { return };
    let Some(site) = app
        .tabs
        .iter()
        .find(|tab| tab.id == id)
        .and_then(|tab| site_key(&tab.state.url))
    else {
        return;
    };
    let value = (app.preferences.default_zoom + 0.1).clamp(0.5, 3.0);
    app.preferences.site_zoom.insert(site, value);
    if let Some(view) = app
        .tabs
        .iter()
        .find(|tab| tab.id == id)
        .and_then(|tab| tab.view.as_ref())
    {
        view.webview().set_zoom_level(value);
    }
    app.status
        .set_text("Current-site zoom override applied and saved");
    persist_session(&app);
}

fn set_chrome_theme(dark: bool) {
    if let Some(settings) = gtk::Settings::default() {
        settings.set_property(
            "gtk-theme-name",
            if dark { "Adwaita-dark" } else { "Adwaita" },
        );
        settings.set_property("gtk-application-prefer-dark-theme", dark);
    }
}

fn set_chrome_system_theme() {
    if let Some(settings) = gtk::Settings::default() {
        settings.reset_property("gtk-theme-name");
        settings.reset_property("gtk-application-prefer-dark-theme");
    }
}

fn show_about() {
    let major = unsafe { webkit_ffi::webkit_get_major_version() };
    let minor = unsafe { webkit_ffi::webkit_get_minor_version() };
    let micro = unsafe { webkit_ffi::webkit_get_micro_version() };
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("About Lumen Browser");
    window.set_default_size(520, 260);
    let panel = gtk::Box::new(gtk::Orientation::Vertical, 10);
    panel.set_margin_top(16);
    panel.set_margin_bottom(16);
    panel.set_margin_start(16);
    panel.set_margin_end(16);
    panel.pack_start(
        &gtk::Label::new(Some(&format!(
            "Lumen Browser 0.1.0\nWebKitGTK {major}.{minor}.{micro}\nRenderer sandbox: forced and verified at startup"
        ))),
        false,
        false,
        0,
    );
    panel.pack_start(
        &gtk::Label::new(Some(
            "Secure DNS: system-managed by systemd-resolved; Lumen does not override the resolver or enable DNS-over-HTTPS.",
        )),
        false,
        false,
        0,
    );
    panel.pack_start(
        &gtk::Label::new(Some(&format!("Profile state: {}", data_path().display()))),
        false,
        false,
        0,
    );
    let close = gtk::Button::with_label("Close");
    let window_for_close = window.clone();
    close.connect_clicked(move |_| window_for_close.close());
    panel.pack_start(&close, false, false, 0);
    window.add(&panel);
    window.show_all();
}

fn open_private_window() {
    let Ok(executable) = std::env::current_exe() else {
        return;
    };
    if std::process::Command::new(executable)
        .arg("--private")
        .spawn()
        .is_err()
    {
        eprintln!("PRIVATE_WINDOW_FAILED");
    }
}

fn show_site_data(browser: &Rc<RefCell<Browser>>) {
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Site data");
    window.set_default_size(720, 480);
    let panel = gtk::Box::new(gtk::Orientation::Vertical, 8);
    panel.set_margin_top(12);
    panel.set_margin_bottom(12);
    panel.set_margin_start(12);
    panel.set_margin_end(12);
    let list = gtk::Box::new(gtk::Orientation::Vertical, 5);
    let types = WebsiteDataTypes::COOKIES
        | WebsiteDataTypes::LOCAL_STORAGE
        | WebsiteDataTypes::SESSION_STORAGE
        | WebsiteDataTypes::INDEXEDDB_DATABASES;
    let manager = browser.borrow().tabs.iter().find_map(|tab| {
        tab.view
            .as_ref()
            .and_then(|view| view.webview().website_data_manager())
    });
    if let Some(manager) = manager {
        let storage = format!(
            "Profile storage: data={} cache={}",
            manager
                .base_data_directory()
                .map(|path| path.to_string())
                .unwrap_or_else(|| "unknown".into()),
            manager
                .base_cache_directory()
                .map(|path| path.to_string())
                .unwrap_or_else(|| "unknown".into())
        );
        panel.pack_start(&gtk::Label::new(Some(&storage)), false, false, 0);
        let list_for_fetch = list.clone();
        manager.clone().fetch(
            types,
            None::<&webkit2gtk::gio::Cancellable>,
            move |result| match result {
                Ok(records) => {
                    if records.is_empty() {
                        list_for_fetch.pack_start(
                            &gtk::Label::new(Some("No cookies or site storage found.")),
                            false,
                            false,
                            0,
                        );
                    }
                    for record in records {
                        let name = record
                            .name()
                            .map(|name| name.to_string())
                            .unwrap_or_else(|| "unknown site".into());
                        let size = record.size(types);
                        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                        let label = gtk::Label::new(Some(&format!(
                            "{name} — cookies/storage: {size} bytes"
                        )));
                        label.set_xalign(0.0);
                        label.set_hexpand(true);
                        let clear = gtk::Button::with_label("Clear this site");
                        let manager_for_clear = manager.clone();
                        let record_for_clear = record.clone();
                        let name_for_clear = name.clone();
                        clear.connect_clicked(move |_| {
                            let name_for_callback = name_for_clear.clone();
                            manager_for_clear.remove(
                                types,
                                &[&record_for_clear],
                                None::<&gtk::gio::Cancellable>,
                                move |result| match result {
                                    Ok(()) => {
                                        eprintln!("SITE_DATA_CLEARED site={name_for_callback}")
                                    }
                                    Err(error) => eprintln!(
                                    "SITE_DATA_CLEAR_FAILED site={name_for_callback} error={error}"
                                ),
                                },
                            );
                        });
                        row.pack_start(&label, true, true, 0);
                        row.pack_start(&clear, false, false, 0);
                        list_for_fetch.pack_start(&row, false, false, 0);
                    }
                    list_for_fetch.show_all();
                }
                Err(error) => {
                    list_for_fetch.pack_start(
                        &gtk::Label::new(Some(&format!("Could not inspect site data: {error}"))),
                        false,
                        false,
                        0,
                    );
                    list_for_fetch.show_all();
                }
            },
        );
    } else {
        panel.pack_start(
            &gtk::Label::new(Some("No live page has a WebKitGTK data store yet.")),
            false,
            false,
            0,
        );
    }
    panel.pack_start(&list, true, true, 0);
    let close = gtk::Button::with_label("Close");
    let window_for_close = window.clone();
    close.connect_clicked(move |_| window_for_close.close());
    panel.pack_start(&close, false, false, 0);
    window.add(&panel);
    window.show_all();
}

fn clear_browsing_data(browser: &Rc<RefCell<Browser>>, range: &str) {
    let range = range.to_string();
    let seconds = match range.as_str() {
        "hour" => 60 * 60,
        "day" => 24 * 60 * 60,
        "week" => 7 * 24 * 60 * 60,
        "month" => 30 * 24 * 60 * 60,
        "all" => 0,
        _ => return,
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    {
        let mut app = browser.borrow_mut();
        if range == "all" {
            app.history.clear();
        } else {
            let cutoff = now.saturating_sub(seconds);
            app.history.retain(|entry| entry.visited_at > 1_000_000_000 && entry.visited_at < cutoff);
        }
        persist_session(&app);
    }
    let types = WebsiteDataTypes::COOKIES
        | WebsiteDataTypes::LOCAL_STORAGE
        | WebsiteDataTypes::SESSION_STORAGE
        | WebsiteDataTypes::INDEXEDDB_DATABASES
        | WebsiteDataTypes::DISK_CACHE;
    let manager = browser.borrow().tabs.iter().find_map(|tab| {
        tab.view.as_ref().and_then(|view| view.webview().website_data_manager())
    });
    if let Some(manager) = manager {
        manager.clear(
            types,
            gtk::glib::TimeSpan::from_seconds(seconds as i64),
            None::<&gtk::gio::Cancellable>,
            move |result| match result {
                Ok(()) => eprintln!("BROWSING_DATA_CLEARED range={range}"),
                Err(error) => eprintln!("BROWSING_DATA_CLEAR_FAILED range={range} error={error}"),
            },
        );
    }
}

fn show_privacy(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "privacy".into();
    open_page_panel(browser);
}

#[allow(dead_code)]
fn show_privacy_window(browser: &Rc<RefCell<Browser>>) {
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Privacy & Security");
    window.set_default_size(620, 300);
    let panel = gtk::Box::new(gtk::Orientation::Vertical, 10);
    panel.set_margin_top(14);
    panel.set_margin_bottom(14);
    panel.set_margin_start(14);
    panel.set_margin_end(14);
    let protection = gtk::CheckButton::with_label("Tracking protection");
    protection.set_active(browser.borrow().protection_enabled);
    let current_site = active_site(browser);
    let site_exception = gtk::CheckButton::with_label("Disable protection for this site");
    site_exception.set_active(
        current_site
            .as_ref()
            .is_some_and(|site| browser.borrow().protection_exceptions.contains(site)),
    );
    let scope = if browser.borrow().private_mode {
        "Private window: history, session restore, and cookies are discarded when it closes."
    } else {
        "Normal window: browsing data is stored in the current user profile."
    };
    panel.pack_start(&gtk::Label::new(Some(scope)), false, false, 0);
    panel.pack_start(&protection, false, false, 0);
    panel.pack_start(&site_exception, false, false, 0);
    panel.pack_start(
        &gtk::Label::new(Some(
            "Protection status is shown for the active site. WebKitGTK filter integration is being verified against this engine build.",
        )),
        false,
        false,
        0,
    );
    let clear_history = gtk::Button::with_label("Clear browsing history");
    let site_data = gtk::Button::with_label("Inspect and clear site data…");
    let app = Rc::clone(browser);
    clear_history.connect_clicked(move |_| {
        let mut app = app.borrow_mut();
        app.history.clear();
        persist_session(&app);
        app.status.set_text("Browsing history cleared");
    });
    let app = Rc::clone(browser);
    site_data.connect_clicked(move |_| show_site_data(&app));
    let close = gtk::Button::with_label("Close");
    let window_for_close = window.clone();
    close.connect_clicked(move |_| window_for_close.close());
    let app = Rc::clone(browser);
    protection.connect_toggled(move |button| {
        let mut app = app.borrow_mut();
        app.protection_enabled = button.is_active();
        app.status.set_text(if app.protection_enabled {
            "Tracking protection enabled"
        } else {
            "Tracking protection disabled"
        });
        refresh_privacy_filters(&app);
    });
    let app = Rc::clone(browser);
    site_exception.connect_toggled(move |button| {
        let mut app = app.borrow_mut();
        if let Some(site) = active_site_from_browser(&app) {
            if button.is_active() {
                if !app.protection_exceptions.contains(&site) {
                    app.protection_exceptions.push(site);
                }
            } else {
                app.protection_exceptions.retain(|item| item != &site);
            }
            refresh_privacy_filters(&app);
            app.status.set_text(if button.is_active() {
                "Tracking protection disabled for this site"
            } else {
                "Tracking protection restored for this site"
            });
        }
    });
    panel.pack_start(&clear_history, false, false, 0);
    panel.pack_start(&site_data, false, false, 0);
    panel.pack_start(&close, false, false, 0);
    window.add(&panel);
    window.show_all();
}

fn search_home_url(search_provider: &str) -> String {
    if let Some(rest) = search_provider.strip_prefix("https://") {
        if let Some(host) = rest.split('/').next().filter(|h| !h.is_empty()) {
            return format!("https://{host}/");
        }
    }
    "https://duckduckgo.com/".into()
}

fn new_tab_url(_browser: &Rc<RefCell<Browser>>) -> String {
    if network_enabled() {
        lumen_browser::HOME_PAGE_URL.to_string()
    } else {
        fixture_url("page-b.html")
    }
}

fn network_enabled() -> bool {
    std::env::var("LUMEN_PREVIEW").as_deref() == Ok("1")
        && std::env::var_os("LUMEN_ENABLE_NETWORK").is_some()
}

fn add_tab(browser: &Rc<RefCell<Browser>>, url: String) {
    if url == lumen_browser::SETTINGS_PAGE_URL {
        open_settings(browser);
        return;
    }
    let (id, content, tab_bar) = {
        let mut app = browser.borrow_mut();
        let id = app.next_id;
        app.next_id += 1;
        (id, app.content.clone(), app.tab_bar.clone())
    };
    let view = build_view(browser, id, &url, &content);
    let _ = view.set_visible(false);
    let tab_button = gtk::Button::with_label(if url == lumen_browser::SETTINGS_PAGE_URL {
        "Settings"
    } else {
        "New tab"
    });
    tab_button.style_context().add_class("lumen-tab");
    tab_button.set_size_request(120, -1);
    let close_button = gtk::Button::with_label("×");
    close_button.style_context().add_class("lumen-tab-close");
    close_button.set_size_request(28, -1);
    close_button.set_tooltip_text(Some("Close tab"));
    if let Some(accessible) = close_button.accessible() {
        accessible.set_name("Close tab");
    }
    let tab_button_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    tab_button_box.pack_start(&tab_button, false, false, 0);
    tab_button_box.pack_start(&close_button, false, false, 0);
    tab_bar.pack_start(&tab_button_box, false, false, 0);
    tab_bar.show_all();
    let state = TabState {
        id,
        title: if url == lumen_browser::SETTINGS_PAGE_URL {
            "Settings".into()
        } else {
            format!("Tab {}", id)
        },
        url: url.clone(),
        scroll_y: 0,
        form_state: String::new(),
        residency: TabResidency::Live,
        last_used: 0,
        pinned: false,
        group: None,
    };
    {
        let mut app = browser.borrow_mut();
        if app.tabs.is_empty() {
            app.session.tabs[0].url = url.clone();
            app.session.tabs[0].title = state.title.clone();
        } else {
            app.session.add_tab(url.clone());
        }
        app.tabs.push(Tab {
            id,
            state,
            favicon_data_url: None,
            loading: url != lumen_browser::SETTINGS_PAGE_URL,
            load_progress: 0.06,
            view: Some(view),
            tab_button: tab_button.clone(),
            tab_container: tab_button_box.clone(),
        });
        persist_session(&app);
    }
    let app = Rc::clone(browser);
    tab_button.connect_clicked(move |_| switch_tab(&app, id));
    let app = Rc::clone(browser);
    close_button.connect_clicked(move |_| close_tab(&app, id));
    switch_tab(browser, id);
}

fn add_metadata_tab(browser: &Rc<RefCell<Browser>>, mut state: TabState) {
    state.residency = TabResidency::RestoredUnloaded;
    let id = state.id;
    let tab_button = gtk::Button::with_label(&state.title);
    tab_button.style_context().add_class("lumen-tab");
    tab_button.set_size_request(120, -1);
    let close_button = gtk::Button::with_label("×");
    close_button.style_context().add_class("lumen-tab-close");
    close_button.set_size_request(28, -1);
    close_button.set_tooltip_text(Some("Close tab"));
    if let Some(accessible) = close_button.accessible() {
        accessible.set_name("Close tab");
    }
    let tab_container = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    tab_container.pack_start(&tab_button, false, false, 0);
    tab_container.pack_start(&close_button, false, false, 0);
    {
        let mut app = browser.borrow_mut();
        app.next_id = app.next_id.max(id.saturating_add(1));
        app.tab_bar.pack_start(&tab_container, false, false, 0);
        app.tabs.push(Tab {
            id,
            state,
            favicon_data_url: None,
            loading: false,
            load_progress: 0.0,
            view: None,
            tab_button: tab_button.clone(),
            tab_container: tab_container.clone(),
        });
    }
    browser.borrow().tab_bar.show_all();
    let app = Rc::clone(browser);
    tab_button.connect_clicked(move |_| switch_tab(&app, id));
    let app = Rc::clone(browser);
    close_button.connect_clicked(move |_| close_tab(&app, id));
}

fn switch_tab(browser: &Rc<RefCell<Browser>>, id: u64) {
    if browser.borrow().settings_open {
        let host = {
            let mut app = browser.borrow_mut();
            app.settings_open = false;
            app.settings_return_tab = None;
            app.settings_host.clone()
        };
        if let Some(host) = host {
            host.hide();
        }
    }
    let close_find_bar = {
        let app = browser.borrow();
        app.active_id != Some(id)
            && app
                .find_ui
                .as_ref()
                .is_some_and(|find| find.host.is_visible())
    };
    if close_find_bar {
        close_find(browser);
    }
    let needs_materialization = browser
        .borrow()
        .tabs
        .iter()
        .find(|tab| tab.id == id)
        .map(|tab| tab.view.is_none())
        .unwrap_or(false);
    if needs_materialization {
        let (url, content) = {
            let app = browser.borrow();
            let tab = app
                .tabs
                .iter()
                .find(|tab| tab.id == id)
                .expect("tab exists");
            (tab.state.url.clone(), app.content.clone())
        };
        let view = build_view(browser, id, &url, &content);
        let mut app = browser.borrow_mut();
        if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.view = Some(view);
            tab.state.residency = TabResidency::Live;
            tab.loading = url != lumen_browser::SETTINGS_PAGE_URL;
            tab.load_progress = 0.06;
        }
        if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.residency = TabResidency::Live;
        }
    }
    let (active_url, active_zoom, tabs, address, link_preview) = {
        let mut app = browser.borrow_mut();
        let Some(active_tab) = app.tabs.iter().find(|tab| tab.id == id) else {
            return;
        };
        let active_url = active_tab.state.url.clone();
        app.active_id = Some(id);
        if let Some(index) = app.session.tabs.iter().position(|tab| tab.id == id) {
            app.session.active = index;
        }
        let active_zoom = app
            .preferences
            .site_zoom
            .get(&site_key(&active_url).unwrap_or_default())
            .copied()
            .unwrap_or(app.preferences.default_zoom);
        let tabs = app
            .tabs
            .iter()
            .map(|tab| {
                (
                    tab.id == id,
                    tab.view.as_ref().map(|view| view.webview().clone()),
                    tab.tab_button.clone(),
                )
            })
            .collect::<Vec<_>>();
        app.usage_counter = app.usage_counter.saturating_add(1);
        let usage = app.usage_counter;
        if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.state.last_used = usage;
        }
        if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.last_used = usage;
        }
        persist_session(&app);
        (
            active_url,
            active_zoom,
            tabs,
            app.address.clone(),
            app.hovered_link.clone(),
        )
    };
    for (active, view, button) in tabs {
        if let Some(view) = view {
            view.set_visible(active);
            if active {
                view.set_zoom_level(active_zoom);
            }
        }
        if active {
            button.style_context().add_class("lumen-active-tab");
        } else {
            button.style_context().remove_class("lumen-active-tab");
        }
        button.set_sensitive(!active);
    }
    address.set_text(&active_url);
    if let Some(link) = link_preview {
        link.hide();
    }
    update_loading_overlay(browser);
    notify_shell(browser);
    if close_find_bar {
        focus_active_page(browser);
    }
    if std::env::var_os("LUMEN_VIEWPORT_CHECK").is_some() {
        let app = Rc::clone(browser);
        gtk::glib::timeout_add_local_once(Duration::from_millis(250), move || {
            report_active_viewport(&app, "tab-activation");
        });
    }
    maybe_auto_reclaim(browser);
}

fn maybe_auto_reclaim(browser: &Rc<RefCell<Browser>>) {
    let victim = {
        let app = browser.borrow();
        let Some(limit) = app.auto_reclaim_limit else {
            return;
        };
        let Some(active_id) = app.active_id else {
            return;
        };
        choose_lru_victim(&app.session.tabs, active_id, limit).filter(|id| {
            app.tabs.iter().any(|tab| {
                tab.id == *id
                    && tab.view.is_some()
                    && allowed_navigation(&tab.state.url)
                    && tab.state.form_state.is_empty()
            })
        })
    };
    if let Some(id) = victim {
        discard_tab(browser, id, "Automatically reclaimed inactive tab");
    }
}

fn zoom_for_url(browser: &Rc<RefCell<Browser>>, url: &str) -> f64 {
    let app = browser.borrow();
    site_key(url)
        .and_then(|site| app.preferences.site_zoom.get(&site).copied())
        .unwrap_or(app.preferences.default_zoom)
}

fn install_react_chrome(
    browser: &Rc<RefCell<Browser>>,
    root: &gtk::Box,
    native_chrome: &gtk::Box,
    content: &gtk::Box,
) -> wry::Result<ReactChrome> {
    root.remove(native_chrome);
    root.remove(content);
    root.set_vexpand(true);
    content.set_vexpand(true);
    let content_overlay = gtk::Overlay::new();
    content_overlay.set_vexpand(true);
    content_overlay.set_hexpand(true);
    content_overlay.add(content);
    let settings_host = gtk::Box::new(gtk::Orientation::Vertical, 0);
    settings_host.set_widget_name("lumen-settings-host");
    settings_host.set_vexpand(true);
    settings_host.set_hexpand(true);
    settings_host.hide();
    content_overlay.add_overlay(&settings_host);
    let find_host = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    find_host.set_widget_name("lumen-find-bar");
    find_host.style_context().add_class("lumen-find-bar");
    find_host.set_halign(gtk::Align::End);
    find_host.set_valign(gtk::Align::Start);
    find_host.set_margin_top(12);
    find_host.set_margin_end(12);
    let find_entry = gtk::Entry::new();
    find_entry.set_width_chars(24);
    find_entry.set_placeholder_text(Some("Find in page"));
    if let Some(accessible) = find_entry.accessible() {
        accessible.set_name("Find in page");
    }
    let find_count = gtk::Label::new(Some("0 matches"));
    let find_previous = icon_button("go-up-symbolic", "Previous match");
    let find_next = icon_button("go-down-symbolic", "Next match");
    let find_close = icon_button("window-close-symbolic", "Close find bar");
    find_host.pack_start(&find_entry, false, false, 0);
    find_host.pack_start(&find_count, false, false, 0);
    find_host.pack_start(&find_previous, false, false, 0);
    find_host.pack_start(&find_next, false, false, 0);
    find_host.pack_start(&find_close, false, false, 0);
    find_host.set_visible(false);
    content_overlay.add_overlay(&find_host);
    browser.borrow_mut().find_ui = Some(FindUi {
        host: find_host.clone(),
        entry: find_entry.clone(),
        count: find_count,
        active_tab: Rc::new(std::cell::Cell::new(None)),
    });
    let app = Rc::clone(browser);
    find_entry.connect_changed(move |_| perform_find(&app, false));
    let app = Rc::clone(browser);
    find_previous.connect_clicked(move |_| perform_find(&app, true));
    let app = Rc::clone(browser);
    find_next.connect_clicked(move |_| perform_find(&app, false));
    let app = Rc::clone(browser);
    find_close.connect_clicked(move |_| close_find(&app));
    let app = Rc::clone(browser);
    find_entry.connect_key_press_event(move |_, event| {
        let key = event.keyval().name().unwrap_or_default();
        if key == "Escape" {
            close_find(&app);
            return gtk::glib::Propagation::Stop;
        }
        if key == "Return" || key == "KP_Enter" {
            perform_find(
                &app,
                event.state().contains(gtk::gdk::ModifierType::SHIFT_MASK),
            );
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });
    let root_overlay = gtk::Overlay::new();
    root_overlay.set_vexpand(true);
    root_overlay.set_hexpand(true);
    let docked_vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
    docked_vbox.set_vexpand(true);
    docked_vbox.set_hexpand(true);
    let initial_prefs = browser.borrow().preferences.clone();
    let initial_auto_toolbar = initial_prefs.minimal_chrome;
    let toolbar_spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    toolbar_spacer.set_hexpand(true);
    toolbar_spacer.set_size_request(
        -1,
        if initial_auto_toolbar {
            0
        } else {
            toolbar_height(&initial_prefs)
        },
    );
    let body_overlay = gtk::Overlay::new();
    body_overlay.set_vexpand(true);
    body_overlay.set_hexpand(true);
    let docked_hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    docked_hbox.set_vexpand(true);
    docked_hbox.set_hexpand(true);
    let sidebar_spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sidebar_spacer.set_vexpand(true);
    sidebar_spacer.set_size_request(
        if initial_prefs.minimal_chrome {
            0
        } else if initial_prefs.sidebar_collapsed || initial_prefs.layout == "compact" {
            initial_prefs.sidebar_collapsed_width as i32
        } else {
            initial_prefs.sidebar_width as i32
        },
        -1,
    );
    if initial_prefs.sidebar_side == "right" {
        docked_hbox.pack_start(&content_overlay, true, true, 0);
        docked_hbox.pack_start(&sidebar_spacer, false, true, 0);
    } else {
        docked_hbox.pack_start(&sidebar_spacer, false, true, 0);
        docked_hbox.pack_start(&content_overlay, true, true, 0);
    }
    body_overlay.add(&docked_hbox);

    let side_sensor = gtk::EventBox::new();
    side_sensor.set_widget_name("lumen-side-sensor");
    side_sensor.set_visible_window(false);
    side_sensor.set_size_request(6, -1);
    side_sensor.set_valign(gtk::Align::Fill);
    side_sensor.set_halign(if initial_prefs.sidebar_side == "right" {
        gtk::Align::End
    } else {
        gtk::Align::Start
    });
    side_sensor.add_events(
        gtk::gdk::EventMask::ENTER_NOTIFY_MASK | gtk::gdk::EventMask::LEAVE_NOTIFY_MASK,
    );

    let sidebar_host = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sidebar_host.set_widget_name("lumen-sidebar-host");
    sidebar_host.set_vexpand(true);
    sidebar_host.set_hexpand(false);
    sidebar_host.set_valign(gtk::Align::Fill);
    sidebar_host.set_halign(if initial_prefs.sidebar_side == "right" {
        gtk::Align::End
    } else {
        gtk::Align::Start
    });
    sidebar_host.set_size_request(
        if initial_prefs.minimal_chrome
            || (!initial_prefs.sidebar_collapsed && initial_prefs.layout != "compact")
        {
            initial_prefs.sidebar_width as i32
        } else {
            initial_prefs.sidebar_collapsed_width as i32
        },
        -1,
    );
    body_overlay.add_overlay(&side_sensor);
    body_overlay.add_overlay(&sidebar_host);

    docked_vbox.pack_start(&toolbar_spacer, false, false, 0);
    docked_vbox.pack_start(&body_overlay, true, true, 0);
    root_overlay.add(&docked_vbox);

    let top_sensor = gtk::EventBox::new();
    top_sensor.set_widget_name("lumen-top-sensor");
    top_sensor.set_visible_window(false);
    top_sensor.set_size_request(-1, 6);
    top_sensor.set_valign(gtk::Align::Start);
    top_sensor.set_halign(gtk::Align::Fill);
    top_sensor.add_events(
        gtk::gdk::EventMask::ENTER_NOTIFY_MASK | gtk::gdk::EventMask::LEAVE_NOTIFY_MASK,
    );

    let toolbar_host = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    toolbar_host.set_widget_name("lumen-toolbar-host");
    toolbar_host.set_size_request(-1, toolbar_height(&initial_prefs));
    toolbar_host.set_hexpand(true);
    toolbar_host.set_vexpand(false);
    toolbar_host.set_valign(gtk::Align::Start);
    toolbar_host.set_halign(gtk::Align::Fill);

    root_overlay.add_overlay(&top_sensor);
    root_overlay.add_overlay(&toolbar_host);
    let loading_bar = gtk::ProgressBar::new();
    loading_bar.set_widget_name("lumen-loading-bar");
    loading_bar.set_size_request(-1, 3);
    loading_bar.hide();
    root_overlay.add_overlay(&loading_bar);
    root_overlay.set_overlay_pass_through(&loading_bar, true);
    let hovered_link = gtk::Label::new(None);
    hovered_link.set_widget_name("lumen-link-preview");
    hovered_link.set_halign(gtk::Align::Start);
    hovered_link.set_valign(gtk::Align::End);
    hovered_link.set_margin_start(12);
    hovered_link.set_margin_bottom(12);
    hovered_link.set_max_width_chars(90);
    hovered_link.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    hovered_link.hide();
    root_overlay.add_overlay(&hovered_link);
    root_overlay.set_overlay_pass_through(&hovered_link, true);
    {
        let tb_ref = toolbar_host.clone();
        let ts_ref = top_sensor.clone();
        let progress_ref = loading_bar.clone();
        let app_weak = Rc::downgrade(browser);
        root_overlay.connect_get_child_position(move |ov, widget| {
            let w = ov.allocated_width().max(1);
            if widget == ts_ref.upcast_ref::<gtk::Widget>() {
                return Some(gtk::Rectangle::new(0, 0, w, 6));
            }
            if widget == tb_ref.upcast_ref::<gtk::Widget>() {
                let h = app_weak
                    .upgrade()
                    .map(|app| toolbar_height(&app.borrow().preferences))
                    .unwrap_or_else(|| widget.height_request().max(38));
                return Some(gtk::Rectangle::new(0, 0, w, h));
            }
            if widget == progress_ref.upcast_ref::<gtk::Widget>() {
                let y = if tb_ref.is_visible() {
                    tb_ref.allocated_height().max(0)
                } else {
                    0
                };
                return Some(gtk::Rectangle::new(0, y, w, 3));
            }
            None
        });
    }
    let sb_top_offset = Rc::new(std::cell::Cell::new(0_i32));
    {
        let sb_ref = sidebar_host.clone();
        let ss_ref = side_sensor.clone();
        let sb_top = sb_top_offset.clone();
        let app_weak = Rc::downgrade(browser);
        body_overlay.connect_get_child_position(move |ov, widget| {
            let ow = ov.allocated_width().max(1);
            let oh = ov.allocated_height().max(1);
            let right = app_weak
                .upgrade()
                .is_some_and(|app| app.borrow().preferences.sidebar_side == "right");
            if widget == ss_ref.upcast_ref::<gtk::Widget>() {
                let x = if right { (ow - 6).max(0) } else { 0 };
                return Some(gtk::Rectangle::new(x, 0, 6, oh));
            }
            if widget == sb_ref.upcast_ref::<gtk::Widget>() {
                let top = sb_top.get();
                let sw = sb_ref.width_request().max(1).min(ow);
                let x = if right { (ow - sw).max(0) } else { 0 };
                return Some(gtk::Rectangle::new(x, top, sw, (oh - top).max(1)));
            }
            None
        });
    }
    root.pack_start(&root_overlay, true, true, 0);

    {
        let mut app = browser.borrow_mut();
        app.tab_search_anchor = Some(content_overlay.clone().upcast());
        app.toolbar_host = Some(toolbar_host.clone());
        app.loading_bar = Some(loading_bar.clone());
        app.hovered_link = Some(hovered_link.clone());
        app.sidebar_host = Some(sidebar_host.clone());
        app.top_sensor = Some(top_sensor.clone());
        app.side_sensor = Some(side_sensor.clone());
    }

    let shell_views = Rc::new(RefCell::new(Vec::<WebView>::new()));
    let toolbar = build_shell_view(browser, &toolbar_host, "toolbar", Rc::clone(&shell_views));
    let toolbar_webview = toolbar.webview().clone();
    toolbar_webview.set_vexpand(false);
    toolbar_webview.set_valign(gtk::Align::Start);
    toolbar_webview.set_size_request(-1, toolbar_height(&initial_prefs));
    trace_shell_pointer(&toolbar);
    let sidebar = build_shell_view(browser, &sidebar_host, "sidebar", Rc::clone(&shell_views));
    let sidebar_webview = sidebar.webview().clone();
    sidebar_webview.set_hexpand(false);
    trace_shell_pointer(&sidebar);

    let side_gtk_hovered = Rc::new(std::cell::Cell::new(false));
    let side_hold_until = Rc::new(std::cell::Cell::new(None::<std::time::Instant>));
    let top_gtk_hovered = Rc::new(std::cell::Cell::new(false));
    let top_hold_until = Rc::new(std::cell::Cell::new(None::<std::time::Instant>));
    let win_pointer_inside = Rc::new(std::cell::Cell::new(false));
    let last_dev_pos = Rc::new(std::cell::Cell::new((0_i32, 0_i32)));

    if let Some(gtk_win) = browser.borrow().gtk_window.as_ref() {
        gtk_win.add_events(
            gtk::gdk::EventMask::ENTER_NOTIFY_MASK
                | gtk::gdk::EventMask::LEAVE_NOTIFY_MASK
                | gtk::gdk::EventMask::POINTER_MOTION_MASK,
        );
        let inside = win_pointer_inside.clone();
        gtk_win.connect_enter_notify_event(move |_, _| {
            inside.set(true);
            gtk::glib::Propagation::Proceed
        });
        let inside = win_pointer_inside.clone();
        gtk_win.connect_motion_notify_event(move |_, _| {
            inside.set(true);
            gtk::glib::Propagation::Proceed
        });
        let inside = win_pointer_inside.clone();
        let top_h = top_gtk_hovered.clone();
        let side_h = side_gtk_hovered.clone();
        let top_hold = top_hold_until.clone();
        let side_hold = side_hold_until.clone();
        let app_weak = Rc::downgrade(browser);
        gtk_win.connect_leave_notify_event(move |_, event| {
            if matches!(
                event.detail(),
                gtk::gdk::NotifyType::Nonlinear | gtk::gdk::NotifyType::NonlinearVirtual
            ) && event.mode() == gtk::gdk::CrossingMode::Normal
            {
                inside.set(false);
                top_h.set(false);
                side_h.set(false);
                top_hold.set(None);
                side_hold.set(None);
                if let Some(app) = app_weak.upgrade() {
                    let mut app = app.borrow_mut();
                    app.toolbar_hovered = false;
                    app.sidebar_hovered = false;
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }

    {
        let hover = side_gtk_hovered.clone();
        let inside = win_pointer_inside.clone();
        sidebar.webview().connect_enter_notify_event(move |_, _| {
            hover.set(true);
            inside.set(true);
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let hover = side_gtk_hovered.clone();
        let hold = side_hold_until.clone();
        let app_weak = Rc::downgrade(browser);
        sidebar
            .webview()
            .connect_leave_notify_event(move |_, event| {
                if event.detail() != gtk::gdk::NotifyType::Inferior {
                    hover.set(false);
                    if let Some(app) = app_weak.upgrade() {
                        app.borrow_mut().sidebar_hovered = false;
                    }
                    let next = std::time::Instant::now() + Duration::from_millis(120);
                    if hold.get().is_none_or(|cur| cur < next) {
                        hold.set(Some(next));
                    }
                }
                gtk::glib::Propagation::Proceed
            });
    }
    {
        let app_weak = Rc::downgrade(browser);
        let hold = side_hold_until.clone();
        let host_weak = sidebar_host.downgrade();
        let sensor_weak = side_sensor.downgrade();
        let inside = win_pointer_inside.clone();
        side_sensor.connect_enter_notify_event(move |_, _| {
            inside.set(true);
            if let Some(app) = app_weak.upgrade() {
                if app.borrow().preferences.minimal_chrome {
                    hold.set(Some(std::time::Instant::now() + Duration::from_millis(240)));
                    let width = app.borrow().preferences.sidebar_width as i32;
                    if let Some(host) = host_weak.upgrade() {
                        host.set_size_request(width, -1);
                        host.show_all();
                        host.queue_resize();
                    }
                    if let Some(sensor) = sensor_weak.upgrade() {
                        sensor.hide();
                    }
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }

    {
        let app_weak = Rc::downgrade(browser);
        toolbar_webview.add_events(gtk::gdk::EventMask::BUTTON_PRESS_MASK);
        toolbar_webview.connect_button_press_event(move |_, event| {
            if event.button() == 1 {
                if let Some(app) = app_weak.upgrade() {
                    app.borrow_mut().last_toolbar_press =
                        (event.root().0 as i32, event.root().1 as i32, event.time());
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let hover = top_gtk_hovered.clone();
        let inside = win_pointer_inside.clone();
        toolbar_webview.connect_enter_notify_event(move |_, _| {
            hover.set(true);
            inside.set(true);
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let app_weak = Rc::downgrade(browser);
        toolbar_webview.connect_focus_out_event(move |_, _| {
            if let Some(app) = app_weak.upgrade() {
                let mut app = app.borrow_mut();
                if !app.chrome_popup_open {
                    app.chrome_focused = false;
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let hover = top_gtk_hovered.clone();
        let hold = top_hold_until.clone();
        let app_weak = Rc::downgrade(browser);
        toolbar_webview.connect_leave_notify_event(move |_, event| {
            if event.detail() != gtk::gdk::NotifyType::Inferior {
                hover.set(false);
                if let Some(app) = app_weak.upgrade() {
                    app.borrow_mut().toolbar_hovered = false;
                }
                let next = std::time::Instant::now() + Duration::from_millis(120);
                if hold.get().is_none_or(|cur| cur < next) {
                    hold.set(Some(next));
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let app_weak = Rc::downgrade(browser);
        let hold = top_hold_until.clone();
        let host_weak = toolbar_host.downgrade();
        let sensor_weak = top_sensor.downgrade();
        let inside = win_pointer_inside.clone();
        top_sensor.connect_enter_notify_event(move |_, _| {
            inside.set(true);
            if let Some(app) = app_weak.upgrade() {
                let prefs = app.borrow().preferences.clone();
                if prefs.minimal_chrome {
                    hold.set(Some(std::time::Instant::now() + Duration::from_millis(240)));
                    if let Some(host) = host_weak.upgrade() {
                        host.set_size_request(-1, toolbar_height(&prefs));
                        host.show_all();
                    }
                    if let Some(sensor) = sensor_weak.upgrade() {
                        sensor.hide();
                    }
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }

    let settings = build_shell_view(browser, &settings_host, "settings", Rc::clone(&shell_views));
    settings_host.hide();
    shell_views.borrow_mut().push(toolbar);
    shell_views.borrow_mut().push(sidebar);
    shell_views.borrow_mut().push(settings);
    browser.borrow_mut().shell_views = Some(Rc::clone(&shell_views));
    browser.borrow_mut().settings_host = Some(settings_host);
    broadcast_shell_state(browser, &shell_views);

    let weak = Rc::downgrade(browser);
    let toolbar_weak = toolbar_host.downgrade();
    let toolbar_spacer_weak = toolbar_spacer.downgrade();
    let top_sensor_weak = top_sensor.downgrade();
    let sidebar_weak = sidebar_host.downgrade();
    let sidebar_spacer_weak = sidebar_spacer.downgrade();
    let side_sensor_weak = side_sensor.downgrade();
    let docked_hbox_weak = docked_hbox.downgrade();
    let body_overlay_weak = body_overlay.downgrade();
    let root_overlay_weak = root_overlay.downgrade();
    let views_weak = Rc::downgrade(&shell_views);
    let was_minimal = Rc::new(std::cell::Cell::new(initial_prefs.minimal_chrome));
    gtk::glib::timeout_add_local(Duration::from_millis(16), move || {
        let (
            Some(app_rc),
            Some(toolbar_host),
            Some(toolbar_spacer),
            Some(top_sensor),
            Some(sidebar_host),
            Some(sidebar_spacer),
            Some(side_sensor),
            Some(docked_hbox),
            Some(body_overlay),
        ) = (
            weak.upgrade(),
            toolbar_weak.upgrade(),
            toolbar_spacer_weak.upgrade(),
            top_sensor_weak.upgrade(),
            sidebar_weak.upgrade(),
            sidebar_spacer_weak.upgrade(),
            side_sensor_weak.upgrade(),
            docked_hbox_weak.upgrade(),
            body_overlay_weak.upgrade(),
        )
        else {
            return gtk::glib::ControlFlow::Break;
        };

        let now = std::time::Instant::now();
        let prefs = app_rc.borrow().preferences.clone();
        let minimal = prefs.minimal_chrome;
        if !was_minimal.get() && minimal {
            top_gtk_hovered.set(false);
            side_gtk_hovered.set(false);
            top_hold_until.set(None);
            side_hold_until.set(None);
            let mut app = app_rc.borrow_mut();
            app.toolbar_hovered = false;
            app.sidebar_hovered = false;
            app.chrome_focused = false;
            app.chrome_popup_open = false;
        }
        was_minimal.set(minimal);
        let auto_toolbar = minimal;
        let tb_height = toolbar_height(&prefs);
        let is_collapsed_pref = prefs.sidebar_collapsed || prefs.layout == "compact";
        let sidebar_side_align = if prefs.sidebar_side == "right" {
            gtk::Align::End
        } else {
            gtk::Align::Start
        };

        if !auto_toolbar {
            top_hold_until.set(None);
        } else if top_hold_until.get().is_some_and(|until| now >= until) {
            top_hold_until.set(None);
        }
        if !minimal {
            side_hold_until.set(None);
        } else if side_hold_until.get().is_some_and(|until| now >= until) {
            side_hold_until.set(None);
        }
        if !minimal && !prefs.sidebar_hover {
            side_hold_until.set(None);
        }

        let top_holding = top_hold_until.get().is_some_and(|until| now < until);
        let side_holding = side_hold_until.get().is_some_and(|until| now < until);

        // Never hold the browser state borrow across GTK show/hide calls: hiding
        // a focused widget emits focus-out synchronously, and those callbacks
        // borrow the same state.
        let (
            gtk_window,
            mut toolbar_hovered,
            mut sidebar_hovered,
            chrome_focused,
            chrome_popup_open,
        ) = {
            let app = app_rc.borrow();
            (
                app.gtk_window.clone(),
                app.toolbar_hovered,
                app.sidebar_hovered,
                app.chrome_focused,
                app.chrome_popup_open,
            )
        };

        let (ptr_in_top_edge, ptr_in_toolbar, ptr_in_side_edge, ptr_in_sidebar) = gtk_window
            .as_ref()
            .and_then(|win| {
                let gdk_win = win.window()?;
                let seat = gdk_win.display().default_seat()?;
                let pointer = seat.pointer()?;
                let (_subwin, px, py, _) = gdk_win.device_position(&pointer);
                let win_w = win.allocated_width();
                let win_h = win.allocated_height();
                if (px, py) != last_dev_pos.get() && (px, py) != (0, 0) {
                    last_dev_pos.set((px, py));
                    if px >= 0 && py >= 0 && px < win_w && py < win_h {
                        win_pointer_inside.set(true);
                    }
                }
                if !win_pointer_inside.get() || px < 0 || py < 0 || px >= win_w || py >= win_h {
                    win_pointer_inside.set(false);
                    top_gtk_hovered.set(false);
                    side_gtk_hovered.set(false);
                    return Some((false, false, false, false));
                }
                let in_top_edge = py <= 6;
                let in_toolbar = py <= tb_height;
                let in_side_edge = if prefs.sidebar_side == "right" {
                    px >= win_w - 6
                } else {
                    px <= 6
                };
                let sb_w = sidebar_host.allocated_width().max(1);
                let sb_top =
                    if auto_toolbar && (top_gtk_hovered.get() || toolbar_hovered || in_toolbar) {
                        tb_height
                    } else {
                        0
                    };
                let in_sidebar = py >= sb_top
                    && if prefs.sidebar_side == "right" {
                        px >= win_w - sb_w
                    } else {
                        px <= sb_w
                    };
                Some((in_top_edge, in_toolbar, in_side_edge, in_sidebar))
            })
            .unwrap_or((false, false, false, false));

        let ptr_in_win = win_pointer_inside.get();
        if ptr_in_win && !ptr_in_toolbar && !chrome_popup_open {
            top_gtk_hovered.set(false);
            toolbar_hovered = false;
        }
        if ptr_in_win && !ptr_in_sidebar {
            side_gtk_hovered.set(false);
            sidebar_hovered = false;
        }
        let toolbar_visible = !auto_toolbar
            || (ptr_in_win
                && (top_gtk_hovered.get()
                    || toolbar_hovered
                    || ptr_in_top_edge
                    || (toolbar_host.is_visible() && ptr_in_toolbar)))
            || top_holding
            || chrome_focused
            || chrome_popup_open;

        let sidebar_hover_active = (ptr_in_win
            && (side_gtk_hovered.get()
                || sidebar_hovered
                || ptr_in_side_edge
                || (sidebar_host.is_visible() && ptr_in_sidebar)))
            || side_holding;
        let sidebar_visible = !minimal || sidebar_hover_active;
        let sidebar_expanded = if minimal {
            sidebar_hover_active
        } else {
            !is_collapsed_pref
                || (prefs.sidebar_hover
                    && (side_gtk_hovered.get() || sidebar_hovered || ptr_in_sidebar))
        };

        let target_toolbar_spacer = if auto_toolbar { 0 } else { tb_height };
        if toolbar_spacer.height_request() != target_toolbar_spacer {
            toolbar_spacer.set_size_request(-1, target_toolbar_spacer);
        }
        if auto_toolbar && toolbar_spacer.is_visible() {
            toolbar_spacer.hide();
        } else if !auto_toolbar && !toolbar_spacer.is_visible() {
            toolbar_spacer.show();
        }
        if toolbar_host.height_request() != tb_height {
            toolbar_host.set_size_request(-1, tb_height);
            toolbar_webview.set_size_request(-1, tb_height);
        }
        if toolbar_visible {
            if !toolbar_host.is_visible() {
                toolbar_host.show_all();
            }
            if top_sensor.is_visible() {
                top_sensor.hide();
            }
        } else {
            if toolbar_host.is_visible() {
                toolbar_host.hide();
                top_gtk_hovered.set(false);
                toolbar_hovered = false;
            }
            if auto_toolbar && !top_sensor.is_visible() {
                top_sensor.show();
            } else if !auto_toolbar && top_sensor.is_visible() {
                top_sensor.hide();
            }
        }

        if side_sensor.halign() != sidebar_side_align {
            side_sensor.set_halign(sidebar_side_align);
        }
        if sidebar_host.halign() != sidebar_side_align {
            sidebar_host.set_halign(sidebar_side_align);
        }
        let target_sidebar_margin_top = if auto_toolbar && toolbar_visible {
            tb_height
        } else {
            0
        };
        if sb_top_offset.get() != target_sidebar_margin_top {
            sb_top_offset.set(target_sidebar_margin_top);
            sidebar_host.queue_resize();
        }

        let target_sidebar_spacer = if minimal {
            0
        } else if is_collapsed_pref {
            prefs.sidebar_collapsed_width as i32
        } else {
            prefs.sidebar_width as i32
        };
        if sidebar_spacer.width_request() != target_sidebar_spacer {
            sidebar_spacer.set_size_request(target_sidebar_spacer, -1);
        }
        if minimal && sidebar_spacer.is_visible() {
            sidebar_spacer.hide();
        } else if !minimal && !sidebar_spacer.is_visible() {
            sidebar_spacer.show();
        }
        docked_hbox.reorder_child(
            &sidebar_spacer,
            if prefs.sidebar_side == "right" { 1 } else { 0 },
        );

        let target_sidebar_width = if sidebar_expanded {
            prefs.sidebar_width as i32
        } else {
            prefs.sidebar_collapsed_width as i32
        };
        if sidebar_visible {
            if !sidebar_host.is_visible() {
                sidebar_host.set_size_request(target_sidebar_width, -1);
                sidebar_webview.set_size_request(target_sidebar_width, -1);
                sidebar_host.show_all();
                sidebar_host.queue_resize();
                body_overlay.queue_resize();
            } else {
                let current = sidebar_host.width_request();
                if current != target_sidebar_width || sidebar_host.allocated_width() != current {
                    let animated =
                        gtk::Settings::default().is_some_and(|s| s.is_gtk_enable_animations());
                    let next = if animated && (target_sidebar_width - current).abs() > 2 {
                        current + ((target_sidebar_width - current) as f64 * 0.25).round() as i32
                    } else {
                        target_sidebar_width
                    };
                    sidebar_host.set_size_request(next, -1);
                    sidebar_webview.set_size_request(next, -1);
                    sidebar_host.queue_resize();
                    body_overlay.queue_resize();
                }
            }
            if side_sensor.is_visible() {
                side_sensor.hide();
            }
        } else {
            if sidebar_host.is_visible() {
                sidebar_host.hide();
                side_gtk_hovered.set(false);
                sidebar_hovered = false;
            }
            if minimal && !side_sensor.is_visible() {
                side_sensor.show();
            } else if !minimal && side_sensor.is_visible() {
                side_sensor.hide();
            }
        }

        let next_sidebar_revealed = if minimal {
            sidebar_visible
        } else {
            is_collapsed_pref && sidebar_expanded
        };
        let next_toolbar_revealed = toolbar_visible;
        let state_changed = {
            let mut app = app_rc.borrow_mut();
            app.toolbar_hovered = toolbar_hovered;
            app.sidebar_hovered = sidebar_hovered;
            let changed = app.sidebar_revealed != next_sidebar_revealed
                || app.toolbar_revealed != next_toolbar_revealed;
            app.sidebar_revealed = next_sidebar_revealed;
            app.toolbar_revealed = next_toolbar_revealed;
            changed
        };
        if state_changed {
            if let Some(root_overlay) = root_overlay_weak.upgrade() {
                root_overlay.queue_resize();
            }
            if let Some(views) = views_weak.upgrade() {
                broadcast_shell_state(&app_rc, &views);
            }
        }
        gtk::glib::ControlFlow::Continue
    });
    layout_probe::install(browser, &root, &shell_views);
    Ok(ReactChrome { views: shell_views })
}

fn ui_asset_root() -> PathBuf {
    let installed = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(PathBuf::from))
        .map(|bin| bin.join("../share/lumen-browser/ui"));
    installed
        .filter(|path| path.join("index.html").is_file())
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui/dist"))
}

fn safe_wallpaper_filename(name: &str) -> Option<&str> {
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return None;
    }
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".png")
        || lower.ends_with(".webp")
    {
        Some(name)
    } else {
        None
    }
}

fn is_valid_wallpaper_value(value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    if let Some(name) = value.strip_prefix("preset:") {
        return safe_wallpaper_filename(name).is_some();
    }
    if let Some(name) = value.strip_prefix("custom:") {
        return safe_wallpaper_filename(name).is_some();
    }
    false
}

fn image_mime_for_path(relative: &str) -> &'static str {
    match relative
        .rsplit('.')
        .next()
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        _ => "application/octet-stream",
    }
}

fn custom_wallpapers_dir() -> PathBuf {
    data_path()
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("wallpapers")
}

fn list_custom_wallpapers() -> Vec<String> {
    let dir = custom_wallpapers_dir();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if safe_wallpaper_filename(&name).is_some() {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    items.sort();
    items.reverse();
    items
}

fn reload_home_tabs(browser: &Rc<RefCell<Browser>>) {
    let views = {
        let app = browser.borrow();
        app.tabs
            .iter()
            .filter(|tab| {
                tab.state.url == lumen_browser::HOME_PAGE_URL || tab.state.url == "lumen://home/"
            })
            .filter_map(|tab| tab.view.as_ref().map(|view| view.webview().clone()))
            .collect::<Vec<_>>()
    };
    for view in views {
        view.reload();
    }
}

fn choose_custom_wallpaper(browser: &Rc<RefCell<Browser>>) {
    let parent = browser.borrow().gtk_window.clone();
    let dialog = gtk::FileChooserDialog::with_buttons(
        Some("Choose Home Page Wallpaper"),
        parent.as_ref(),
        gtk::FileChooserAction::Open,
        &[
            ("Cancel", gtk::ResponseType::Cancel),
            ("Open", gtk::ResponseType::Accept),
        ],
    );
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("Images (PNG, JPEG, WebP)"));
    filter.add_mime_type("image/png");
    filter.add_mime_type("image/jpeg");
    filter.add_mime_type("image/webp");
    filter.add_pattern("*.png");
    filter.add_pattern("*.jpg");
    filter.add_pattern("*.jpeg");
    filter.add_pattern("*.webp");
    dialog.add_filter(filter);
    let chosen = if dialog.run() == gtk::ResponseType::Accept {
        dialog.filename()
    } else {
        None
    };
    unsafe {
        dialog.destroy();
    }
    let Some(source) = chosen else {
        return;
    };
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .filter(|e| matches!(e.as_str(), "png" | "jpg" | "jpeg" | "webp"))
        .unwrap_or_else(|| "jpg".to_string());
    let dir = custom_wallpapers_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(1);
    let dest_name = format!("custom-{stamp}.{ext}");
    let dest = dir.join(&dest_name);
    if std::fs::copy(&source, &dest).is_err() {
        return;
    }
    {
        let mut app = browser.borrow_mut();
        app.preferences.home_wallpaper = format!("custom:{dest_name}");
        persist_session(&app);
    }
    reload_home_tabs(browser);
}

fn remove_custom_wallpaper(browser: &Rc<RefCell<Browser>>, name: &str) {
    let Some(safe_name) = safe_wallpaper_filename(name).map(str::to_string) else {
        return;
    };
    let path = custom_wallpapers_dir().join(&safe_name);
    let _ = std::fs::remove_file(path);
    {
        let mut app = browser.borrow_mut();
        let target = format!("custom:{safe_name}");
        if app.preferences.home_wallpaper == target {
            app.preferences.home_wallpaper.clear();
        }
        persist_session(&app);
    }
    reload_home_tabs(browser);
}

fn build_shell_view(
    browser: &Rc<RefCell<Browser>>,
    host: &gtk::Box,
    chrome: &str,
    shell_views: Rc<RefCell<Vec<WebView>>>,
) -> WebView {
    let app = Rc::clone(browser);
    let views = Rc::clone(&shell_views);
    let focused = chrome != "settings";
    let pointer_trace_script = if std::env::var_os("LUMEN_TRACE_POINTER").is_some() {
        r#"document.addEventListener('pointerdown',e=>{window.__lumenPointerAt=Date.now();window.__lumenPointerTarget=e.target?.closest?.('button,input')?.getAttribute('aria-label')||e.target?.textContent?.trim()?.slice(0,40)||e.target?.tagName||'unknown'},true);document.addEventListener('click',()=>{if(window.ipc)window.ipc.postMessage(JSON.stringify({kind:'browser-command',command:{type:'pointerTrace',stage:'dom-click',detail:String(window.__lumenPointerTarget||'unknown')}}))},true);"#
    } else {
        ""
    };
    WebViewBuilder::new()
        .with_focused(focused)
        .with_transparent(chrome != "page")
        .with_initialization_script(pointer_trace_script)
        .with_custom_protocol("lumen-shell".into(), move |_id, request| {
            let relative = request.uri().path().trim_start_matches('/').to_string();
            let relative = if relative.is_empty() || relative == "index.html" {
                "index.html".to_string()
            } else {
                relative
            };
            let path = if let Some(name) = relative
                .strip_prefix("custom-wallpapers/")
                .and_then(safe_wallpaper_filename)
            {
                custom_wallpapers_dir().join(name)
            } else {
                ui_asset_root().join(&relative)
            };
            let body = std::fs::read(path).unwrap_or_default();
            let mime = image_mime_for_path(&relative);
            wry::http::Response::builder()
                .status(if body.is_empty() { 404 } else { 200 })
                .header("Content-Type", mime)
                .body(Cow::Owned(body))
                .unwrap()
        })
        .with_ipc_handler(move |request| {
            if request.uri().scheme_str() != Some("lumen-shell") {
                eprintln!("BRIDGE_REJECTED untrusted_origin={:?}", request.uri());
                return;
            }
            let Ok(message) = serde_json::from_str::<serde_json::Value>(request.body()) else {
                return;
            };
            if message
                .pointer("/command/type")
                .and_then(|value| value.as_str())
                == Some("getState")
            {
                broadcast_shell_state(&app, &views);
                return;
            }
            if let Some(command) = bridge::parse_trusted(request.body(), Some("lumen-shell")) {
                if let bridge::BrowserCommand::PointerTrace { stage, detail } = &command {
                    if std::env::var_os("LUMEN_TRACE_POINTER").is_some() {
                        eprintln!("POINTER_TRACE stage={stage} detail={detail}");
                    }
                    return;
                }
                if std::env::var_os("LUMEN_TRACE_BRIDGE").is_some() {
                    eprintln!("SHELL_COMMAND {}", request.body());
                }
                if std::env::var_os("LUMEN_TRACE_POINTER").is_some() {
                    eprintln!("POINTER_TRACE stage=rust-command command={command:?}");
                }
                apply_shell_command(&app, command);
                broadcast_shell_state(&app, &views);
            }
        })
        .with_url(format!("lumen-shell://index.html?chrome={chrome}"))
        .build_gtk(host)
        .expect("create trusted React chrome view")
}

fn apply_shell_command(browser: &Rc<RefCell<Browser>>, command: bridge::BrowserCommand) {
    match command {
        bridge::BrowserCommand::Navigate { url } => {
            browser.borrow().address.set_text(&url);
            navigate_from_address(browser);
        }
        bridge::BrowserCommand::CreateTab { url } => {
            let target = url.unwrap_or_else(|| new_tab_url(browser));
            if allowed_navigation(&target) {
                add_tab(browser, target);
            }
        }
        bridge::BrowserCommand::CloseTab { id } => close_tab(browser, id),
        bridge::BrowserCommand::TogglePinned { id } => toggle_tab_pinned(browser, id),
        bridge::BrowserCommand::SetTabGroup { id, name } => set_tab_group(browser, id, name),
        bridge::BrowserCommand::ActivateTab { id } => switch_tab(browser, id),
        bridge::BrowserCommand::Reload { id } => {
            mark_tab_loading(browser, id);
            if let Some(view) = native_view_for_tab(browser, id) {
                view.reload();
            }
        }
        bridge::BrowserCommand::Back { id } => {
            if let Some(view) = native_view_for_tab(browser, id) {
                view.go_back();
            }
        }
        bridge::BrowserCommand::Forward { id } => {
            if let Some(view) = native_view_for_tab(browser, id) {
                view.go_forward();
            }
        }
        bridge::BrowserCommand::Stop { id } => {
            if let Some(view) = native_view_for_tab(browser, id) {
                view.stop_loading();
            }
            let mut app = browser.borrow_mut();
            if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
                tab.loading = false;
            }
            drop(app);
            update_loading_overlay(browser);
            notify_shell(browser);
        }
        bridge::BrowserCommand::ToggleDevTools => {}
        bridge::BrowserCommand::OpenSettings => open_settings(browser),
        bridge::BrowserCommand::OpenPrivacy => show_privacy(browser),
        bridge::BrowserCommand::OpenHistory => show_history(browser),
        bridge::BrowserCommand::OpenBookmarks => show_bookmarks(browser),
        bridge::BrowserCommand::RestoreClosedTab => reopen_closed_tab(browser),
        bridge::BrowserCommand::SetSitePermission { site, permission, allowed } => set_site_permission(browser, &site, &permission, allowed),
        bridge::BrowserCommand::SaveNamedSession { name } => save_named_session(browser, &name),
        bridge::BrowserCommand::RestoreNamedSession { name } => restore_named_session(browser, &name),
        bridge::BrowserCommand::DeleteNamedSession { name } => delete_named_session(browser, &name),
        bridge::BrowserCommand::ClearHistory => {
            let mut app = browser.borrow_mut();
            app.history.clear();
            persist_session(&app);
        }
        bridge::BrowserCommand::ClearBrowsingData { range } => clear_browsing_data(browser, &range),
        bridge::BrowserCommand::RemoveBookmark { url } => {
            let mut app = browser.borrow_mut();
            app.bookmarks.retain(|bookmark| bookmark.url != url);
            persist_session(&app);
        }
        bridge::BrowserCommand::ImportBookmarks { items } => {
            let mut app = browser.borrow_mut();
            for item in items.into_iter().filter(|item| allowed_navigation(&item.url) && item.title.len() <= 512) {
                if !app.bookmarks.iter().any(|bookmark| bookmark.url == item.url) {
                    app.bookmarks.push(item);
                }
            }
            persist_session(&app);
        }
        bridge::BrowserCommand::SetProtectionEnabled { enabled } => {
            let mut app = browser.borrow_mut();
            app.protection_enabled = enabled;
            refresh_privacy_filters(&app);
        }
        bridge::BrowserCommand::SetSiteProtectionException { site, enabled } => {
            let mut app = browser.borrow_mut();
            if active_site_from_browser(&app).as_deref() == Some(site.as_str()) {
                if enabled && !app.protection_exceptions.contains(&site) {
                    app.protection_exceptions.push(site);
                } else if !enabled {
                    app.protection_exceptions.retain(|item| item != &site);
                }
                refresh_privacy_filters(&app);
            }
        }
        bridge::BrowserCommand::OpenSiteData => show_site_data(browser),
        bridge::BrowserCommand::FocusPage => {
            {
                let mut app = browser.borrow_mut();
                app.chrome_focused = false;
                app.chrome_popup_open = false;
            }
            focus_active_page(browser);
        }
        bridge::BrowserCommand::SetChromeFocus { focused } => {
            browser.borrow_mut().chrome_focused = focused
        }
        bridge::BrowserCommand::SetChromeHover { area, hovered } => {
            let mut app = browser.borrow_mut();
            match area.as_str() {
                "sidebar" => {
                    app.sidebar_hovered =
                        hovered && app.sidebar_host.as_ref().is_some_and(|h| h.is_visible());
                }
                "toolbar" => {
                    app.toolbar_hovered =
                        hovered && app.toolbar_host.as_ref().is_some_and(|h| h.is_visible());
                }
                _ => {}
            }
        }
        bridge::BrowserCommand::WindowClose => {
            if let Some(win) = browser.borrow().gtk_window.as_ref().cloned() {
                win.close();
            }
        }
        bridge::BrowserCommand::WindowMinimize => {
            if let Some(win) = browser.borrow().gtk_window.as_ref().cloned() {
                win.iconify();
            }
        }
        bridge::BrowserCommand::WindowMaximize => {
            if let Some(win) = browser.borrow().gtk_window.as_ref().cloned() {
                if win.is_maximized() {
                    win.unmaximize();
                } else {
                    win.maximize();
                }
            }
        }
        bridge::BrowserCommand::WindowDrag => {
            let (win, (x, y, time)) = {
                let app = browser.borrow();
                (app.gtk_window.clone(), app.last_toolbar_press)
            };
            if let Some(win) = win {
                win.begin_move_drag(1, x, y, time);
            }
        }
        bridge::BrowserCommand::PointerTrace { .. } => {}
        bridge::BrowserCommand::OpenMenu => {
            let existing_menu = {
                let app = browser.borrow();
                app.main_menu
                    .clone()
                    .map(|popup| (popup, app.chrome_popup_open))
            };
            if let Some((popup, open)) = existing_menu {
                if open {
                    popup.popdown();
                } else {
                    browser.borrow_mut().chrome_popup_open = true;
                    popup.popup();
                }
                return;
            }
            browser.borrow_mut().chrome_popup_open = true;
            let views = browser.borrow().shell_views.clone();
            if let Some(views) = views {
                let views = views.borrow();
                if let Some(toolbar) = views.first() {
                    let widget = toolbar.webview();
                    let popup = gtk::Popover::new(Some(&widget));
                    popup.set_modal(true);
                    popup.style_context().add_class("lumen-main-menu");
                    apply_native_widget_theme(&popup, &browser.borrow().preferences);
                    popup.set_pointing_to(&gtk::gdk::Rectangle::new(
                        widget.allocated_width() - 40,
                        40,
                        28,
                        16,
                    ));
                    let app = Rc::downgrade(browser);
                    popup.connect_closed(move |_| {
                        if std::env::var_os("LUMEN_TRACE_POINTER").is_some() {
                            eprintln!("POINTER_TRACE stage=gtk-popover-closed");
                        }
                        if let Some(app) = app.upgrade() {
                            let mut app = app.borrow_mut();
                            app.chrome_popup_open = false;
                            app.chrome_focused = false;
                            app.toolbar_hovered = false;
                        }
                    });
                    let items = gtk::Box::new(gtk::Orientation::Vertical, 4);
                    let mut first_action = None;
                    for (label, action) in [
                        ("Find in Page  ·  Ctrl+F", 0),
                        ("Search Tabs  ·  Ctrl+Shift+A", 1),
                        ("Settings", 2),
                        ("Privacy & Security", 3),
                        ("Downloads", 4),
                    ] {
                        let button = gtk::Button::with_label(label);
                        let app = Rc::downgrade(browser);
                        let pop = popup.clone();
                        button.connect_clicked(move |_| {
                            if std::env::var_os("LUMEN_TRACE_POINTER").is_some() {
                                eprintln!("POINTER_TRACE stage=gtk-action action={label}");
                            }
                            pop.popdown();
                            if let Some(app) = app.upgrade() {
                                match action {
                                    0 => open_find(&app),
                                    1 => open_tab_search(&app),
                                    2 => open_settings(&app),
                                    3 => show_privacy(&app),
                                    _ => show_downloads(&app),
                                }
                                notify_shell(&app);
                            }
                        });
                        if first_action.is_none() {
                            first_action = Some(button.clone());
                        }
                        items.pack_start(&button, false, false, 0);
                    }
                    let focused_action = Rc::new(std::cell::Cell::new(0_usize));
                    let items_for_keys = items.clone();
                    let focused_action_for_keys = Rc::clone(&focused_action);
                    popup.connect_key_press_event(move |popover, event| {
                        let key = event
                            .keyval()
                            .name()
                            .map(|name| name.to_ascii_lowercase())
                            .unwrap_or_default();
                        let children = items_for_keys.children();
                        if children.is_empty() {
                            return gtk::glib::Propagation::Proceed;
                        }
                        let last = children.len() - 1;
                        let index = focused_action_for_keys.get().min(last);
                        match key.as_str() {
                            "escape" => {
                                popover.popdown();
                                gtk::glib::Propagation::Stop
                            }
                            "return" | "kp_enter" | "space" => {
                                if let Some(button) = children[index].downcast_ref::<gtk::Button>()
                                {
                                    button.clicked();
                                }
                                gtk::glib::Propagation::Stop
                            }
                            "down" | "tab" => {
                                let next = (index + 1) % children.len();
                                focused_action_for_keys.set(next);
                                children[next].grab_focus();
                                gtk::glib::Propagation::Stop
                            }
                            "up" | "iso_left_tab" => {
                                let previous = if index == 0 { last } else { index - 1 };
                                focused_action_for_keys.set(previous);
                                children[previous].grab_focus();
                                gtk::glib::Propagation::Stop
                            }
                            _ => gtk::glib::Propagation::Proceed,
                        }
                    });
                    popup.add(&items);
                    browser.borrow_mut().main_menu = Some(popup.clone());
                    popup.show_all();
                    popup.popup();
                    if let Some(button) = first_action {
                        focused_action.set(0);
                        button.grab_focus();
                    }
                }
            }
        }
        bridge::BrowserCommand::CloseSettings => close_settings(browser),
        bridge::BrowserCommand::OpenDownloads => show_downloads(browser),
        bridge::BrowserCommand::OpenDownloadsFolder => open_downloads_folder(browser),
        bridge::BrowserCommand::ChooseDownloadFolder => choose_download_folder(browser),
        bridge::BrowserCommand::CancelDownload { id } => cancel_download(browser, id),
        bridge::BrowserCommand::RetryDownload { id } => retry_download(browser, id),
        bridge::BrowserCommand::DismissDownload { id } => dismiss_download(browser, id),
        bridge::BrowserCommand::OpenDownloadedFile { id } => open_download(browser, id),
        bridge::BrowserCommand::ShowDownloadFolder { id } => show_download_folder(browser, id),
        bridge::BrowserCommand::ChooseWallpaper => choose_custom_wallpaper(browser),
        bridge::BrowserCommand::RemoveCustomWallpaper { name } => {
            remove_custom_wallpaper(browser, &name)
        }
        bridge::BrowserCommand::SetPreference { key, value } => {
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
                        .filter(|v| matches!(*v, "default" | "large"))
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
                    "shortcutFocusAddress" | "shortcutCommandPalette" | "shortcutNewTab" | "shortcutCloseTab" => value
                        .as_str()
                        .filter(|v| valid_keyboard_shortcut(v))
                        .map(|v| match key.as_str() {
                            "shortcutFocusAddress" => app.preferences.shortcut_focus_address = v.to_string(),
                            "shortcutCommandPalette" => app.preferences.shortcut_command_palette = v.to_string(),
                            "shortcutNewTab" => app.preferences.shortcut_new_tab = v.to_string(),
                            _ => app.preferences.shortcut_close_tab = v.to_string(),
                        })
                        .is_some(),
                    "gestureLeft" | "gestureRight" | "gestureUp" | "gestureDown" => value
                        .as_str()
                        .filter(|v| matches!(*v, "none" | "back" | "forward" | "reload" | "newTab" | "closeTab" | "restoreClosedTab"))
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
                            app.preferences.home_favorites_mode =
                                if v { "hover" } else { "off" }.into();
                        })
                        .is_some(),
                    "homeShowHistory" => value
                        .as_bool()
                        .map(|v| {
                            app.preferences.home_show_history = v;
                            app.preferences.home_history_mode =
                                if v { "hover" } else { "off" }.into();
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
                        if let Some(view) = tab.view.as_ref() { let _ = view.evaluate_script(&script); }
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
    }
}

fn shell_state(browser: &Browser) -> serde_json::Value {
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

fn open_settings(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "settings".into();
    open_page_panel(browser);
}

fn open_page_panel(browser: &Rc<RefCell<Browser>>) {
    let (host, active_view) = {
        let mut app = browser.borrow_mut();
        let Some(host) = app.settings_host.clone() else {
            drop(app);
            show_settings(browser);
            return;
        };
        if app.settings_open {
            return;
        }
        app.settings_return_tab = app.active_id;
        app.settings_open = true;
        app.chrome_popup_open = false;
        let active_view = app
            .tabs
            .iter()
            .find(|tab| Some(tab.id) == app.active_id)
            .and_then(|tab| tab.view.as_ref())
            .map(|view| view.webview().clone());
        (host, active_view)
    };
    if let Some(view) = active_view {
        view.set_visible(false);
    }
    host.show_all();
    notify_shell(browser);
    focus_active_page(browser);
}

fn close_settings(browser: &Rc<RefCell<Browser>>) {
    let (host, return_tab, active_tab) = {
        let mut app = browser.borrow_mut();
        if !app.settings_open {
            return;
        }
        app.settings_open = false;
        (
            app.settings_host.clone(),
            app.settings_return_tab.take(),
            app.active_id,
        )
    };
    if let Some(host) = host {
        host.hide();
    }
    if let Some(view) = active_tab.and_then(|id| native_view_for_tab(browser, id)) {
        view.set_visible(true);
    }
    if let Some(id) = return_tab.filter(|id| Some(*id) != active_tab) {
        switch_tab(browser, id);
    } else {
        notify_shell(browser);
        focus_active_page(browser);
    }
}

fn broadcast_shell_state(browser: &Rc<RefCell<Browser>>, views: &Rc<RefCell<Vec<WebView>>>) {
    let payload =
        serde_json::to_string(&shell_state(&browser.borrow())).unwrap_or_else(|_| "{}".into());
    let script = format!("window.dispatchEvent(new CustomEvent('lumen-state',{{detail:{{kind:'state',state:{payload}}}}}));");
    for view in views.borrow().iter() {
        let _ = view.evaluate_script(&script);
    }
}

fn update_loading_overlay(browser: &Rc<RefCell<Browser>>) {
    let (bar, loading, progress) = {
        let app = browser.borrow();
        let active = app.tabs.iter().find(|tab| Some(tab.id) == app.active_id);
        (
            app.loading_bar.clone(),
            active.is_some_and(|tab| tab.loading),
            active.map(|tab| tab.load_progress).unwrap_or(0.0),
        )
    };
    if let Some(bar) = bar {
        if loading {
            bar.set_fraction(progress.clamp(0.06, 0.95));
            bar.show();
        } else {
            bar.hide();
        }
    }
}

fn mark_tab_loading(browser: &Rc<RefCell<Browser>>, id: u64) {
    let mut app = browser.borrow_mut();
    if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
        if tab.state.url == lumen_browser::SETTINGS_PAGE_URL {
            return;
        }
        tab.loading = true;
        tab.load_progress = 0.06;
    }
    drop(app);
    update_loading_overlay(browser);
    notify_shell(browser);
}

fn notify_shell(browser: &Rc<RefCell<Browser>>) {
    let views = browser.borrow().shell_views.clone();
    if let Some(views) = views {
        broadcast_shell_state(browser, &views);
    }
}

fn download_filename(suggested: &str) -> String {
    PathBuf::from(suggested)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty() && *name != "." && *name != "..")
        .unwrap_or("download")
        .to_string()
}

fn downloads_directory() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let explicit = std::env::var_os("XDG_DOWNLOAD_DIR").map(PathBuf::from);
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    let config_text = std::fs::read_to_string(config.join("user-dirs.dirs")).ok();
    resolve_download_dir(&home, explicit.as_deref(), config_text.as_deref())
}

fn preference_downloads_directory(browser: &Browser) -> PathBuf {
    if !browser.preferences.downloads_directory.is_empty() {
        return PathBuf::from(&browser.preferences.downloads_directory);
    }
    downloads_directory()
}

fn choose_download_destination(
    browser: &Rc<RefCell<Browser>>,
    suggested_name: &str,
    directory: &std::path::Path,
) -> Option<PathBuf> {
    let parent = browser.borrow().gtk_window.clone();
    let dialog = gtk::FileChooserDialog::with_buttons(
        Some("Save download"),
        parent.as_ref(),
        gtk::FileChooserAction::Save,
        &[("Cancel", gtk::ResponseType::Cancel), ("Save", gtk::ResponseType::Accept)],
    );
    dialog.set_current_folder(directory);
    dialog.set_current_name(&download_filename(suggested_name));
    let path = if dialog.run() == gtk::ResponseType::Accept { dialog.filename() } else { None };
    dialog.close();
    path
}

fn resolve_download_dir(
    home: &std::path::Path,
    explicit: Option<&std::path::Path>,
    config: Option<&str>,
) -> PathBuf {
    if let Some(path) = explicit.filter(|path| path.is_absolute()) {
        return path.to_path_buf();
    }
    if let Some(value) = config.and_then(|contents| {
        contents.lines().find_map(|line| {
            line.strip_prefix("XDG_DOWNLOAD_DIR=")
                .map(|value| value.trim().trim_matches('"').trim_matches('\''))
        })
    }) {
        let value = value.replace("$HOME", &home.to_string_lossy());
        let path = value
            .strip_prefix("~/")
            .map(|tail| home.join(tail))
            .unwrap_or_else(|| PathBuf::from(value));
        if path.is_absolute() {
            return path;
        }
    }
    home.join("Downloads")
}

fn unique_download_path_in(base: &std::path::Path, filename: &str) -> PathBuf {
    let _ = std::fs::create_dir_all(base);
    let name = download_filename(filename);
    let path = PathBuf::from(&name);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let extension = path.extension().and_then(|s| s.to_str());
    for suffix in 0..10000 {
        let candidate_name = if suffix == 0 {
            name.clone()
        } else if let Some(extension) = extension {
            format!("{stem} ({suffix}).{extension}")
        } else {
            format!("{stem} ({suffix})")
        };
        let candidate = base.join(candidate_name);
        if !candidate.exists() {
            return candidate;
        }
    }
    base.join(format!("{}-{}", std::process::id(), name))
}

fn assign_download_destination(browser: &Rc<RefCell<Browser>>, source: &str, destination: PathBuf) {
    if std::env::var_os("LUMEN_TRACE_DOWNLOADS").is_some() {
        eprintln!(
            "DOWNLOAD_DESTINATION source={source} path={}",
            destination.display()
        );
    }
    if let Some(record) = browser
        .borrow_mut()
        .downloads
        .iter_mut()
        .find(|record| record.source == source && record.destination.is_none())
    {
        record.name = destination
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Download")
            .to_string();
        record.destination = Some(destination);
    }
    notify_shell(browser);
    refresh_downloads_window(browser);
}

#[cfg(test)]
mod download_tests {
    use super::*;

    #[test]
    fn download_destinations_keep_existing_files_and_strip_directories() {
        let root = std::env::temp_dir().join(format!("lumen-download-test-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let existing = root.join("report.txt");
        std::fs::write(&existing, b"existing data").unwrap();
        let next = unique_download_path_in(&root, "../../report.txt");
        assert_eq!(next.file_name().unwrap(), "report (1).txt");
        assert_eq!(std::fs::read(existing).unwrap(), b"existing data");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn downloads_default_to_profile_home_not_current_directory() {
        let home = PathBuf::from("/tmp/lumen-disposable-profile");
        assert_eq!(
            resolve_download_dir(&home, None, None),
            home.join("Downloads")
        );
        assert_eq!(
            resolve_download_dir(&home, None, Some("XDG_DOWNLOAD_DIR=\"$HOME/Files\"")),
            home.join("Files")
        );
        assert_eq!(
            resolve_download_dir(
                &home,
                Some(std::path::Path::new("/tmp/custom-downloads")),
                None
            ),
            PathBuf::from("/tmp/custom-downloads")
        );
    }
}

fn track_download(browser: &Rc<RefCell<Browser>>, download: &webkit2gtk::Download) {
    download.set_allow_overwrite(false);
    let id = {
        let mut app = browser.borrow_mut();
        let id = app.next_download_id;
        app.next_download_id += 1;
        let source = download
            .request()
            .and_then(|request| request.uri())
            .map(|uri| uri.to_string())
            .unwrap_or_default();
        let name = download
            .response()
            .and_then(|response| response.suggested_filename())
            .map(|name| download_filename(&name))
            .unwrap_or_else(|| "Download".into());
        app.downloads.push(DownloadRecord {
            id,
            name,
            source,
            destination: None,
            received: 0,
            total: None,
            status: "downloading".into(),
            error: None,
        });
        app.download_handles.insert(id, download.clone());
        id
    };

    let app = Rc::clone(browser);
    download.connect_response_notify(move |download| {
        if let Some(response) = download.response() {
            if let Some(record) = app
                .borrow_mut()
                .downloads
                .iter_mut()
                .find(|record| record.id == id)
            {
                let total = response.content_length();
                record.total = (total > 0).then_some(total);
                if record.name == "Download" {
                    record.name = response
                        .suggested_filename()
                        .map(|name| download_filename(&name))
                        .unwrap_or_else(|| "Download".into());
                }
            }
            notify_shell(&app);
            refresh_downloads_window(&app);
        }
    });
    let app = Rc::clone(browser);
    download.connect_received_data(move |download, _| {
        let received = download.received_data_length();
        let total = download
            .response()
            .map(|response| response.content_length())
            .filter(|n| *n > 0);
        if let Some(record) = app
            .borrow_mut()
            .downloads
            .iter_mut()
            .find(|item| item.id == id)
        {
            record.received = received;
            record.total = total;
        }
        notify_shell(&app);
        refresh_downloads_window(&app);
    });
    let app = Rc::clone(browser);
    download.connect_failed(move |_, error| {
        if let Some(record) = app
            .borrow_mut()
            .downloads
            .iter_mut()
            .find(|item| item.id == id)
        {
            if record.status != "cancelled" {
                record.status = "failed".into();
                record.error = Some(error.to_string());
            }
        }
        app.borrow_mut().download_handles.remove(&id);
        notify_shell(&app);
        refresh_downloads_window(&app);
    });
    let app = Rc::clone(browser);
    download.connect_finished(move |download| {
        let received = download.received_data_length();
        let total = download
            .response()
            .map(|response| response.content_length())
            .filter(|total| *total > 0);
        let completion_error = incomplete_download_error(received, total);
        let partial_file = {
            let mut app = app.borrow_mut();
            app.downloads
                .iter_mut()
                .find(|item| item.id == id)
                .and_then(|record| {
                    if record.status != "downloading" {
                        return None;
                    }
                    record.received = received;
                    record.total = total;
                    if let Some(error) = completion_error {
                        record.status = "failed".into();
                        record.error = Some(error);
                        record.destination.clone()
                    } else {
                        record.status = "complete".into();
                        record.error = None;
                        None
                    }
                })
        };
        if let Some(path) = partial_file {
            let _ = std::fs::remove_file(path);
        }
        app.borrow_mut().download_handles.remove(&id);
        notify_shell(&app);
        refresh_downloads_window(&app);
    });
    notify_shell(browser);
    refresh_downloads_window(browser);
}

fn refresh_downloads_window(browser: &Rc<RefCell<Browser>>) {
    let (list, records) = {
        let app = browser.borrow();
        if app.downloads_window.is_none() {
            return;
        }
        let Some(list) = app.downloads_list.clone() else {
            return;
        };
        (list, app.downloads.clone())
    };
    for child in list.children() {
        list.remove(&child);
    }
    if records.is_empty() {
        let empty = gtk::Label::new(Some("No downloads yet"));
        empty.set_margin_top(20);
        empty.set_margin_bottom(20);
        list.pack_start(&empty, false, false, 0);
    }
    for record in records {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let details = gtk::Box::new(gtk::Orientation::Vertical, 3);
        details.set_hexpand(true);
        let title = gtk::Label::new(Some(&record.name));
        title.set_xalign(0.0);
        let status_text = match record.status.as_str() {
            "downloading" => match record.total {
                Some(total) => format!(
                    "{} / {}",
                    format_bytes(record.received),
                    format_bytes(total)
                ),
                None => format!("{} received · size unknown", format_bytes(record.received)),
            },
            "complete" => record
                .destination
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "Complete".into()),
            "failed" => record
                .error
                .clone()
                .unwrap_or_else(|| "Download failed".into()),
            _ => "Cancelled".into(),
        };
        let subtitle = gtk::Label::new(Some(&status_text));
        subtitle.set_xalign(0.0);
        subtitle.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        details.pack_start(&title, false, false, 0);
        details.pack_start(&subtitle, false, false, 0);
        row.pack_start(&details, true, true, 0);
        if record.status == "downloading" {
            let progress = gtk::ProgressBar::new();
            if let Some(total) = record.total.filter(|total| *total > 0) {
                progress.set_fraction((record.received as f64 / total as f64).clamp(0.0, 1.0));
            } else {
                progress.pulse();
            }
            progress.set_size_request(100, -1);
            row.pack_start(&progress, false, false, 0);
            let cancel = gtk::Button::with_label("Cancel");
            let app = Rc::downgrade(browser);
            cancel.connect_clicked(move |_| {
                if let Some(app) = app.upgrade() {
                    cancel_download(&app, record.id);
                }
            });
            row.pack_start(&cancel, false, false, 0);
        } else {
            let action = gtk::Button::with_label(if record.status == "failed" {
                "Retry"
            } else if record.status == "complete" {
                "Open"
            } else {
                "Dismiss"
            });
            let app = Rc::downgrade(browser);
            let id = record.id;
            let status = record.status.clone();
            action.connect_clicked(move |_| {
                if let Some(app) = app.upgrade() {
                    if status == "failed" {
                        retry_download(&app, id);
                    } else if status == "complete" {
                        open_download(&app, id);
                    } else {
                        dismiss_download(&app, id);
                    }
                }
            });
            row.pack_start(&action, false, false, 0);
        }
        if record.status == "complete" {
            let folder = gtk::Button::with_label("Show in Folder");
            let app = Rc::downgrade(browser);
            let id = record.id;
            folder.connect_clicked(move |_| {
                if let Some(app) = app.upgrade() {
                    show_download_folder(&app, id);
                }
            });
            row.pack_start(&folder, false, false, 0);
        }
        list.pack_start(&row, false, false, 6);
    }
    list.show_all();
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn show_downloads(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "downloads".into();
    open_page_panel(browser);
}

#[allow(dead_code)]
fn show_downloads_window(browser: &Rc<RefCell<Browser>>) {
    let mut app = browser.borrow_mut();
    if app.downloads_window.is_none() {
        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        window.set_title("Downloads — Lumen Browser");
        window.set_default_size(620, 420);
        let list = gtk::Box::new(gtk::Orientation::Vertical, 8);
        list.set_border_width(14);
        let scroll = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
        scroll.add(&list);
        window.add(&scroll);
        let weak = Rc::downgrade(browser);
        window.connect_delete_event(move |_, _| {
            if let Some(app) = weak.upgrade() {
                let mut app = app.borrow_mut();
                app.downloads_window = None;
                app.downloads_list = None;
            }
            glib::Propagation::Proceed
        });
        app.downloads_window = Some(window);
        app.downloads_list = Some(list);
    }
    let window = app.downloads_window.clone().unwrap();
    drop(app);
    refresh_downloads_window(browser);
    window.show_all();
    window.present();
}

fn cancel_download(browser: &Rc<RefCell<Browser>>, id: u64) {
    let handle = {
        let mut app = browser.borrow_mut();
        if let Some(record) = app.downloads.iter_mut().find(|record| record.id == id) {
            record.status = "cancelled".into();
            record.error = None;
        }
        app.download_handles.get(&id).cloned()
    };
    if let Some(handle) = handle {
        handle.cancel();
    }
    notify_shell(browser);
    refresh_downloads_window(browser);
}

fn retry_download(browser: &Rc<RefCell<Browser>>, id: u64) {
    let (source, context) = {
        let app = browser.borrow();
        let source = app
            .downloads
            .iter()
            .find(|record| record.id == id)
            .map(|record| record.source.clone());
        let context = app
            .active_id
            .and_then(|active| app.tabs.iter().find(|tab| tab.id == active))
            .and_then(|tab| tab.view.as_ref())
            .and_then(|view| view.webview().context());
        (source, context)
    };
    if let (Some(source), Some(context)) = (source, context) {
        if source.starts_with("https://") || source.starts_with("http://") {
            let _ = context.download_uri(&source);
        }
    }
}

fn open_download(browser: &Rc<RefCell<Browser>>, id: u64) {
    let path = browser
        .borrow()
        .downloads
        .iter()
        .find(|record| record.id == id)
        .filter(|record| record.status == "complete")
        .and_then(|record| record.destination.clone());
    if let Some(path) = path {
        let uri = gtk::gio::File::for_path(path).uri();
        if let Err(error) =
            gtk::show_uri_on_window(None::<&gtk::Window>, &uri, gtk::current_event_time())
        {
            eprintln!("DOWNLOAD_OPEN_FAILED {error}");
        }
    }
}

fn show_download_folder(browser: &Rc<RefCell<Browser>>, id: u64) {
    let parent = browser
        .borrow()
        .downloads
        .iter()
        .find(|record| record.id == id)
        .and_then(|record| record.destination.as_ref())
        .and_then(|path| path.parent())
        .map(PathBuf::from);
    if let Some(parent) = parent {
        let uri = gtk::gio::File::for_path(parent).uri();
        if let Err(error) =
            gtk::show_uri_on_window(None::<&gtk::Window>, &uri, gtk::current_event_time())
        {
            eprintln!("DOWNLOAD_FOLDER_FAILED {error}");
        }
    }
}

fn open_downloads_folder(browser: &Rc<RefCell<Browser>>) {
    let path = preference_downloads_directory(&browser.borrow());
    let _ = std::fs::create_dir_all(&path);
    let uri = gtk::gio::File::for_path(path).uri();
    if let Err(error) = gtk::show_uri_on_window(None::<&gtk::Window>, &uri, gtk::current_event_time()) {
        eprintln!("DOWNLOAD_FOLDER_FAILED {error}");
    }
}

fn choose_download_folder(browser: &Rc<RefCell<Browser>>) {
    let parent = browser.borrow().gtk_window.clone();
    let dialog = gtk::FileChooserDialog::with_buttons(
        Some("Choose download folder"),
        parent.as_ref(),
        gtk::FileChooserAction::SelectFolder,
        &[("Cancel", gtk::ResponseType::Cancel), ("Choose", gtk::ResponseType::Accept)],
    );
    if dialog.run() == gtk::ResponseType::Accept {
        if let Some(path) = dialog.filename().filter(|path| path.is_dir()) {
            let mut app = browser.borrow_mut();
            app.preferences.downloads_directory = path.to_string_lossy().into_owned();
            persist_session(&app);
        }
    }
    dialog.close();
    notify_shell(browser);
}

fn dismiss_download(browser: &Rc<RefCell<Browser>>, id: u64) {
    let mut app = browser.borrow_mut();
    if app.download_handles.contains_key(&id) {
        return;
    }
    app.downloads.retain(|record| record.id != id);
    drop(app);
    notify_shell(browser);
    refresh_downloads_window(browser);
}

fn escape_html(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn search_engine_name(provider: &str) -> &'static str {
    let lower = provider.to_ascii_lowercase();
    if lower.contains("google") {
        "Google"
    } else if lower.contains("brave") {
        "Brave"
    } else if lower.contains("startpage") {
        "Startpage"
    } else if lower.contains("kagi") {
        "Kagi"
    } else if lower.contains("bing") {
        "Bing"
    } else if lower.contains("duckduckgo") {
        "DuckDuckGo"
    } else {
        "Search"
    }
}

fn search_engine_svg(provider: &str) -> &'static str {
    let lower = provider.to_ascii_lowercase();
    if lower.contains("google") {
        r##"<svg class="engine-svg" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true"><path fill="#4285F4" d="M17.64 9.2c0-.64-.06-1.25-.16-1.84H9v3.48h4.84a4.14 4.14 0 0 1-1.8 2.72v2.26h2.91c1.7-1.57 2.69-3.88 2.69-6.62Z"/><path fill="#34A853" d="M9 18c2.43 0 4.47-.8 5.96-2.18l-2.91-2.26c-.8.54-1.83.86-3.05.86-2.35 0-4.34-1.58-5.05-3.71H.95v2.33A9 9 0 0 0 9 18Z"/><path fill="#FBBC05" d="M3.95 10.71A5.41 5.41 0 0 1 3.67 9c0-.59.1-1.17.28-1.71V4.96H.95A9 9 0 0 0 0 9c0 1.45.35 2.82.95 4.04l3-2.33Z"/><path fill="#EA4335" d="M9 3.58c1.32 0 2.51.45 3.44 1.35l2.58-2.59C13.46.89 11.43 0 9 0A9 9 0 0 0 .95 4.96l3 2.33C4.66 5.16 6.65 3.58 9 3.58Z"/></svg>"##
    } else if lower.contains("duckduckgo") {
        r##"<svg class="engine-svg" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true"><circle cx="9" cy="9" r="8.5" fill="#DE5833"/><path fill="#FFF" d="M7.2 4.3c2.1 0 3.7 1.3 3.7 3.2 0 .7-.2 1.3-.5 1.8l2.5.4c.5.1.7.7.2 1-.7.5-1.7.7-2.6.6.1 1-.3 2.1-1.1 2.7H6.6c-.8-.9-1.2-2.2-1.2-3.7V7.4c0-1.8.8-3.1 1.8-3.1Z"/><circle cx="8.4" cy="7.2" r=".8" fill="#1F2937"/></svg>"##
    } else if lower.contains("brave") {
        r##"<svg class="engine-svg" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true"><path fill="#FB542B" d="M9 1 2.6 3.5l1 7.3L9 17l5.4-6.2 1-7.3L9 1Z"/><path fill="#FFF" d="M9 4.2 5.4 6l.5 4.4L9 13.8l3.1-3.4.5-4.4L9 4.2Zm0 2.2 1.7.9-.3 2.1L9 10.9 7.6 9.4l-.3-2.1L9 6.4Z"/></svg>"##
    } else if lower.contains("startpage") {
        r##"<svg class="engine-svg" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true"><circle cx="8.2" cy="8.2" r="5.3" fill="none" stroke="#6573FF" stroke-width="2.1"/><path stroke="#6573FF" stroke-width="2.1" stroke-linecap="round" d="m12.2 12.2 3.8 3.8"/><circle cx="8.2" cy="8.2" r="2.1" fill="#6573FF"/></svg>"##
    } else if lower.contains("kagi") {
        r##"<svg class="engine-svg" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true"><circle cx="9" cy="9" r="8" fill="#FFB319"/><path fill="#1E293B" d="M5.5 11.8c0-2.5 1.8-4.5 3.9-4.5 1.7 0 3.1 1.2 3.1 2.9 0 1.3-.9 2.3-2.2 2.3-.9 0-1.7-.6-1.8-1.5-.1-.7.4-1.3 1-1.3.4 0 .7.2.8.6h1c-.1-.9-.9-1.5-1.9-1.5-1.2 0-2.2 1-2.2 2.4 0 1.4 1.1 2.5 2.6 2.5 1.9 0 3.4-1.5 3.4-3.6 0-2.4-2-4.2-4.6-4.2-3 0-5.1 2.4-5.1 5.9h2Z"/></svg>"##
    } else if lower.contains("bing") {
        r##"<svg class="engine-svg" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true"><path fill="#008373" d="M3.6 1.8 6.4 2.8v9.8l4.4-2.5-2.1-1-1.3-3.2 6.8 2.4v3.4L6.4 16.2 3.6 14.6V1.8Z"/></svg>"##
    } else {
        r##"<svg class="engine-svg" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"##
    }
}

fn home_wallpaper_path(spec: &str) -> Option<String> {
    if let Some(name) = spec
        .strip_prefix("preset:")
        .and_then(safe_wallpaper_filename)
    {
        return Some(format!("wallpapers/{name}"));
    }
    if let Some(name) = spec
        .strip_prefix("custom:")
        .and_then(safe_wallpaper_filename)
    {
        return Some(format!("custom-wallpapers/{name}"));
    }
    None
}

fn display_host(url: &str) -> &str {
    url.strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .or_else(|| url.strip_prefix("file://"))
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or(url)
}

fn render_home_page(browser: &Rc<RefCell<Browser>>) -> String {
    let (
        theme,
        accent,
        provider,
        bookmarks,
        history,
        is_private,
        wallpaper,
        favorites_mode,
        history_mode,
        reduce_motion,
        high_contrast,
        strong_focus,
    ) = {
        let app = browser.borrow();
        let fav_mode = if !app.preferences.home_show_favorites
            && app.preferences.home_favorites_mode == "hover"
        {
            "off".to_string()
        } else {
            app.preferences.home_favorites_mode.clone()
        };
        let hist_mode =
            if !app.preferences.home_show_history && app.preferences.home_history_mode == "hover" {
                "off".to_string()
            } else {
                app.preferences.home_history_mode.clone()
            };
        (
            app.preferences.theme.clone(),
            app.preferences.accent.clone(),
            app.search_provider.clone(),
            app.bookmarks.clone(),
            app.history.clone(),
            app.private_mode,
            app.preferences.home_wallpaper.clone(),
            fav_mode,
            hist_mode,
            app.preferences.reduce_motion,
            app.preferences.high_contrast,
            app.preferences.strong_focus,
        )
    };
    let engine_name = search_engine_name(&provider);
    let engine_svg = search_engine_svg(&provider);
    let theme_class = match theme.as_str() {
        "light" => "theme-light",
        "dark" => "theme-dark",
        _ => "theme-system",
    };
    let wallpaper_url = home_wallpaper_path(&wallpaper);
    let has_wallpaper = wallpaper_url.is_some();

    let (inline_favorites_html, dock_favorites_html) = if favorites_mode != "off" {
        let mut links = Vec::<(String, String)>::new();
        for bm in bookmarks.iter().take(8) {
            if bm.url.starts_with("https://")
                || bm.url.starts_with("http://")
                || bm.url.starts_with("file://")
            {
                let label = if bm.title.trim().is_empty() {
                    bm.url.clone()
                } else {
                    bm.title.clone()
                };
                links.push((label, bm.url.clone()));
            }
        }
        let has_saved = !links.is_empty();
        if !has_saved {
            links.push((engine_name.to_string(), search_home_url(&provider)));
            links.push(("GitHub".to_string(), "https://github.com/".to_string()));
            links.push(("Docs.rs".to_string(), "https://docs.rs/".to_string()));
            links.push((
                "Wikipedia".to_string(),
                "https://www.wikipedia.org/".to_string(),
            ));
        }
        let tiles = links
            .into_iter()
            .map(|(title, url)| {
                let host = display_host(&url);
                let initial = title
                    .chars()
                    .next()
                    .map(|c| c.to_ascii_uppercase().to_string())
                    .unwrap_or_else(|| "L".into());
                format!(
                    r#"<a class="fav-tile" href="{href}"><span class="fav-icon">{initial}</span><span class="fav-text"><strong>{title}</strong><small>{host}</small></span></a>"#,
                    href = escape_html(&url),
                    initial = escape_html(&initial),
                    title = escape_html(&title),
                    host = escape_html(host),
                )
            })
            .collect::<Vec<_>>()
            .join("\n          ");
        let hint = if has_saved {
            ""
        } else {
            r#"<span class="section-hint">Ctrl+D to save</span>"#
        };
        if favorites_mode == "always" {
            (
                format!(
                    r#"<section class="home-section" aria-label="Favourites">
        <div class="section-head">
          <h2>Favourites</h2>
          {hint}
        </div>
        <div class="fav-grid">
          {tiles}
        </div>
      </section>"#
                ),
                String::new(),
            )
        } else {
            (
                String::new(),
                format!(
                    r#"<div class="corner-dock corner-left" aria-label="Favourites">
    <div class="dock-sheet">
      <div class="dock-panel">
        <div class="section-head">
          <h2>Favourites</h2>
          {hint}
        </div>
        <div class="dock-fav-grid">
          {tiles}
        </div>
      </div>
    </div>
    <button type="button" class="dock-pill">
      <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
      <span>Favourites</span>
    </button>
  </div>"#
                ),
            )
        }
    } else {
        (String::new(), String::new())
    };

    let (inline_history_html, dock_history_html) = if history_mode != "off" {
        let mut seen = std::collections::HashSet::new();
        let mut items = Vec::<(String, String)>::new();
        for entry in history.iter().rev() {
            if !(entry.url.starts_with("https://")
                || entry.url.starts_with("http://")
                || entry.url.starts_with("file://"))
            {
                continue;
            }
            if !seen.insert(entry.url.clone()) {
                continue;
            }
            let title = if entry.title.trim().is_empty() {
                display_host(&entry.url).to_string()
            } else {
                entry.title.clone()
            };
            items.push((title, entry.url.clone()));
            if items.len() >= 6 {
                break;
            }
        }
        let body = if items.is_empty() {
            r#"<div class="history-empty">No recent pages yet — sites you visit will appear here.</div>"#.to_string()
        } else {
            items
                .into_iter()
                .map(|(title, url)| {
                    let host = display_host(&url);
                    format!(
                        r#"<a class="history-row" href="{href}"><span class="history-dot"></span><span class="history-title">{title}</span><span class="history-host">{host}</span><span class="history-chevron" aria-hidden="true">›</span></a>"#,
                        href = escape_html(&url),
                        title = escape_html(&title),
                        host = escape_html(host),
                    )
                })
                .collect::<Vec<_>>()
                .join("\n          ")
        };
        if history_mode == "always" {
            (
                format!(
                    r#"<section class="home-section" aria-label="History">
        <div class="section-head">
          <h2>History</h2>
        </div>
        <div class="glass-list">
          {body}
        </div>
      </section>"#
                ),
                String::new(),
            )
        } else {
            (
                String::new(),
                format!(
                    r#"<div class="corner-dock corner-right" aria-label="History">
    <div class="dock-sheet">
      <div class="dock-panel dock-panel-history">
        <div class="section-head">
          <h2>History</h2>
        </div>
        <div class="glass-list">
          {body}
        </div>
      </div>
    </div>
    <button type="button" class="dock-pill">
      <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>
      <span>History</span>
    </button>
  </div>"#
                ),
            )
        }
    } else {
        (String::new(), String::new())
    };

    let provider_json = serde_json::to_string(&provider)
        .unwrap_or_else(|_| serde_json::to_string(lumen_browser::DEFAULT_SEARCH_PROVIDER).unwrap());
    let badge_text = if is_private {
        "Lumen · Private"
    } else {
        "Lumen"
    };
    let wallpaper_style = wallpaper_url
        .as_deref()
        .map(|u| format!("background-image: url('{}');", escape_html(u)))
        .unwrap_or_default();
    let mut root_classes = format!(
        "{theme_class}{}{}",
        if has_wallpaper { " has-wallpaper" } else { "" },
        if reduce_motion { " reduce-motion" } else { "" }
    );
    if high_contrast {
        root_classes.push_str(" high-contrast");
    }
    if strong_focus {
        root_classes.push_str(" strong-focus");
    }

    format!(
        r#"<!doctype html>
<html lang="en" class="{root_classes}" style="--accent: {accent};">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Home — Lumen</title>
<style>
  :root, .theme-dark {{
    color-scheme: dark;
    --bg: #121210;
    --glass: #1d1d19;
    --glass-hover: #26251f;
    --hairline: rgba(242, 239, 232, 0.1);
    --specular: none;
    --text: #f1efe9;
    --muted: #b2afa7;
    --soft: color-mix(in srgb, var(--accent) 14%, transparent);
    --ring: color-mix(in srgb, var(--accent) 52%, transparent);
    --scrim: none;
  }}
  .theme-light {{
    color-scheme: light;
    --bg: #f3f1eb;
    --glass: #fffefa;
    --glass-hover: #f7f5ef;
    --hairline: rgba(45, 40, 32, 0.1);
    --specular: none;
    --text: #24231f;
    --muted: #625f57;
    --soft: color-mix(in srgb, var(--accent) 14%, transparent);
    --ring: color-mix(in srgb, var(--accent) 55%, transparent);
    --scrim: none;
  }}
  @media (prefers-color-scheme: light) {{
    .theme-system:not(.has-wallpaper) {{
      color-scheme: light;
      --bg: #f3f1eb;
      --glass: #fffefa;
      --glass-hover: #f7f5ef;
      --hairline: rgba(45, 40, 32, 0.1);
      --specular: none;
      --text: #24231f;
      --muted: #625f57;
      --soft: color-mix(in srgb, var(--accent) 14%, transparent);
      --ring: color-mix(in srgb, var(--accent) 55%, transparent);
      --scrim: none;
    }}
  }}
  .has-wallpaper {{
    --glass: rgba(20, 20, 17, 0.9);
    --glass-hover: rgba(35, 33, 28, 0.96);
    --hairline: rgba(242, 239, 232, 0.18);
    --specular: none;
    --text: #f1efe9;
    --muted: #c4c0b7;
    --scrim: linear-gradient(180deg, rgba(8, 10, 14, 0.34) 0%, rgba(8, 10, 14, 0.48) 55%, rgba(8, 10, 14, 0.68) 100%);
  }}
  * {{ box-sizing: border-box; }}
  html, body {{
    margin: 0;
    min-height: 100%;
    background: var(--bg);
    color: var(--text);
    font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    -webkit-font-smoothing: antialiased;
    text-rendering: optimizeLegibility;
  }}
  body {{
    position: relative;
    display: flex;
    justify-content: center;
    align-items: center;
    padding: 56px 24px 72px;
  }}
  .wallpaper {{
    position: fixed;
    inset: 0;
    z-index: 0;
    background-size: cover;
    background-position: center;
    background-repeat: no-repeat;
  }}
  .scrim {{
    position: fixed;
    inset: 0;
    z-index: 1;
    background: var(--scrim);
    pointer-events: none;
  }}
  main {{
    position: relative;
    z-index: 2;
    width: min(680px, 100%);
    display: flex;
    flex-direction: column;
    gap: 24px;
  }}
  .hero {{
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    text-align: center;
  }}
  .eyebrow {{
    color: var(--muted);
    font-size: 13px;
    font-weight: 500;
  }}
  h1 {{
    margin: 0;
    font-size: clamp(28px, 4vw, 38px);
    font-weight: 500;
    letter-spacing: -0.02em;
    line-height: 1.1;
  }}
  .search-form {{
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px;
    background: var(--glass);
    border: 1px solid var(--hairline);
    border-radius: 12px;
    transition: border-color 160ms ease, background-color 160ms ease;
  }}
  .search-form:focus-within {{
    background: var(--glass-hover);
    border-color: var(--ring);
    box-shadow: 0 0 0 3px var(--soft);
  }}
  .engine-pill {{
    flex: 0 0 auto;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 0 8px;
    border-radius: 8px;
    background: var(--glass-hover);
    border: 1px solid var(--hairline);
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
    letter-spacing: 0;
  }}
  .engine-svg {{
    display: block;
    flex: 0 0 auto;
  }}
  .search-input {{
    flex: 1;
    min-width: 0;
    height: 40px;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--text);
    font-size: 15px;
    font-family: inherit;
    letter-spacing: 0;
  }}
  .search-input::placeholder {{ color: var(--muted); }}
  .search-submit {{
    height: 40px;
    padding: 0 16px;
    border: 0;
    border-radius: 8px;
    background: var(--accent);
    color: #fff;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    transition: background-color 150ms ease;
  }}
  .search-submit:hover {{ opacity: 0.92; }}
  .search-submit:active {{ background: color-mix(in srgb, var(--accent) 88%, black); }}
  .home-section {{
    display: flex;
    flex-direction: column;
    gap: 12px;
  }}
  .section-head {{
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding: 0 4px;
  }}
  .section-head h2 {{
    margin: 0;
    color: var(--muted);
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0;
  }}
  .section-hint {{
    color: var(--muted);
    font-size: 11px;
    opacity: 0.82;
  }}
  .fav-grid {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(154px, 1fr));
    gap: 12px;
  }}
  .fav-tile {{
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
    padding: 12px;
    background: var(--glass);
    border: 1px solid var(--hairline);
    border-radius: 10px;
    color: inherit;
    text-decoration: none;
    transition: background-color 160ms ease, border-color 160ms ease;
  }}
  .fav-tile:hover {{
    background: var(--glass-hover);
    border-color: var(--ring);
  }}
  .fav-icon {{
    display: grid;
    place-items: center;
    flex: 0 0 32px;
    width: 32px;
    height: 32px;
    border-radius: 8px;
    background: var(--soft);
    color: var(--accent);
    font-size: 13px;
    font-weight: 600;
  }}
  .fav-text {{
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }}
  .fav-text strong {{
    font-size: 13px;
    font-weight: 500;
    letter-spacing: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .fav-text small {{
    font-size: 11px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .glass-list {{
    background: var(--glass);
    border: 1px solid var(--hairline);
    border-radius: 12px;
    overflow: hidden;
  }}
  .history-row {{
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    color: inherit;
    text-decoration: none;
    border-top: 1px solid var(--hairline);
    transition: background-color 140ms ease;
  }}
  .history-row:first-child {{
    border-top: 0;
  }}
  .history-row:hover {{
    background: var(--glass-hover);
  }}
  .history-dot {{
    flex: 0 0 6px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    opacity: 0.78;
  }}
  .history-title {{
    flex: 1;
    min-width: 0;
    font-size: 13px;
    font-weight: 500;
    letter-spacing: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .history-host {{
    flex: 0 1 auto;
    max-width: 38%;
    color: var(--muted);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .history-chevron {{
    color: var(--muted);
    font-size: 15px;
    line-height: 1;
    opacity: 0;
    transition: opacity 140ms ease, transform 140ms ease;
  }}
  .history-row:hover .history-chevron {{
    opacity: 0.9;
    transform: none;
  }}
  .history-empty {{
    padding: 12px 16px;
    color: var(--muted);
    font-size: 13px;
    text-align: center;
  }}
  .corner-dock {{
    position: fixed;
    bottom: 24px;
    z-index: 5;
  }}
  .corner-left {{ left: 24px; }}
  .corner-right {{ right: 24px; }}
  .dock-pill {{
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding: 0 12px;
    background: var(--glass);
    border: 1px solid var(--hairline);
    border-radius: 17px;
    color: var(--muted);
    font-family: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: color 150ms ease, background-color 150ms ease, border-color 150ms ease;
  }}
  .corner-dock:hover .dock-pill,
  .corner-dock:focus-within .dock-pill {{
    color: var(--text);
    background: var(--glass-hover);
    border-color: var(--ring);
  }}
  .dock-sheet {{
    position: absolute;
    bottom: 100%;
    padding-bottom: 12px;
    opacity: 0;
    pointer-events: none;
    transform: translateY(4px);
    transition: opacity 180ms cubic-bezier(0.22, 1, 0.36, 1), transform 180ms cubic-bezier(0.22, 1, 0.36, 1);
  }}
  .corner-left .dock-sheet {{
    left: 0;
    transform-origin: bottom left;
  }}
  .corner-right .dock-sheet {{
    right: 0;
    transform-origin: bottom right;
  }}
  .corner-dock:hover .dock-sheet,
  .corner-dock:focus-within .dock-sheet {{
    opacity: 1;
    pointer-events: auto;
    transform: translateY(0);
  }}
  .dock-panel {{
    width: min(360px, calc(100vw - 40px));
    max-height: min(62vh, 420px);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px;
    background: var(--glass);
    border: 1px solid var(--hairline);
    border-radius: 12px;
  }}
  .dock-panel-history {{
    width: min(390px, calc(100vw - 40px));
  }}
  .dock-fav-grid {{
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }}
  .high-contrast {{
    --hairline: rgba(242, 239, 232, 0.3);
    --muted: #d0cdc5;
  }}
  .strong-focus :focus-visible {{ outline: 2px solid var(--accent); outline-offset: 3px; }}
  .strong-focus.high-contrast :focus-visible {{ outline: 3px solid currentColor; }}
  .theme-light.high-contrast {{
    --hairline: rgba(36, 35, 31, 0.32);
    --muted: #45423b;
  }}
  @media (prefers-color-scheme: light) {{
    .theme-system.high-contrast {{
      --hairline: rgba(36, 35, 31, 0.32);
      --muted: #45423b;
    }}
  }}
  .reduce-motion *,
  .reduce-motion *::before,
  .reduce-motion *::after {{
    animation-duration: 0.01ms !important;
    scroll-behavior: auto !important;
    transition-duration: 0.01ms !important;
  }}
  @media (max-width: 600px) {{
    body {{ padding: 40px 16px 64px; }}
    main {{ gap: 20px; }}
    .search-form {{ flex-wrap: wrap; }}
    .engine-pill {{ height: 32px; }}
    .search-input {{ flex-basis: calc(100% - 64px); }}
    .search-submit {{ flex: 1; }}
    .corner-left {{ left: 16px; }}
    .corner-right {{ right: 16px; }}
  }}
</style>
</head>
<body>
  {wallpaper_el}
  <div class="scrim"></div>
  <main>
    <div class="hero">
      <span class="eyebrow">{badge_text}</span>
      <h1>Where to next?</h1>
    </div>
    <form class="search-form" id="home-search">
      <span class="engine-pill">{engine_svg}<span>{engine_name}</span></span>
      <input class="search-input" id="home-query" type="text" autofocus placeholder="Search or enter address" aria-label="Search or enter address" />
      <button class="search-submit" type="submit">Go</button>
    </form>
    {inline_favorites_html}
    {inline_history_html}
  </main>
  {dock_favorites_html}
  {dock_history_html}
  <script>
    const provider = {provider_json};
    document.getElementById('home-search').addEventListener('submit', (e) => {{
      e.preventDefault();
      const raw = document.getElementById('home-query').value.trim();
      if (!raw) return;
      if (/^https?:\/\//i.test(raw)) {{
        window.location.href = raw;
        return;
      }}
      if (!/\s/.test(raw) && (raw === 'localhost' || raw.startsWith('localhost:') || raw.includes('.'))) {{
        window.location.href = 'https://' + raw;
        return;
      }}
      window.location.href = provider.replace('{{query}}', encodeURIComponent(raw).replace(/%20/g, '+'));
    }});
  </script>
</body>
</html>"#,
        root_classes = root_classes,
        accent = escape_html(&accent),
        wallpaper_el = if has_wallpaper {
            format!(r#"<div class="wallpaper" style="{wallpaper_style}"></div>"#)
        } else {
            String::new()
        },
        badge_text = escape_html(badge_text),
        engine_svg = engine_svg,
        engine_name = escape_html(engine_name),
        inline_favorites_html = inline_favorites_html,
        inline_history_html = inline_history_html,
        dock_favorites_html = dock_favorites_html,
        dock_history_html = dock_history_html,
        provider_json = provider_json,
    )
}

fn build_view(browser: &Rc<RefCell<Browser>>, id: u64, url: &str, content: &gtk::Box) -> WebView {
    let app_for_home = Rc::clone(browser);
    let app_for_page = Rc::clone(browser);
    let app_for_title = Rc::clone(browser);
    let app_for_nav = Rc::clone(browser);
    let app_for_ipc = Rc::clone(browser);
    let app_for_download = Rc::clone(browser);
    let gesture_token = gesture_ipc_token();
    let gesture_map = {
        let app = browser.borrow();
        serde_json::json!({
            "left": app.preferences.gesture_left,
            "right": app.preferences.gesture_right,
            "up": app.preferences.gesture_up,
            "down": app.preferences.gesture_down
        })
    };
    let view = WebViewBuilder::new()
        .with_focused(false)
        .with_custom_protocol("lumen".into(), move |_id, request| {
            let relative = request.uri().path().trim_start_matches('/').to_string();
            if let Some(name) = relative
                .strip_prefix("wallpapers/")
                .and_then(safe_wallpaper_filename)
            {
                let path = ui_asset_root().join("wallpapers").join(name);
                let body = std::fs::read(path).unwrap_or_default();
                return wry::http::Response::builder()
                    .status(if body.is_empty() { 404 } else { 200 })
                    .header("Content-Type", image_mime_for_path(name))
                    .body(Cow::Owned(body))
                    .unwrap();
            }
            if let Some(name) = relative
                .strip_prefix("custom-wallpapers/")
                .and_then(safe_wallpaper_filename)
            {
                let path = custom_wallpapers_dir().join(name);
                let body = std::fs::read(path).unwrap_or_default();
                return wry::http::Response::builder()
                    .status(if body.is_empty() { 404 } else { 200 })
                    .header("Content-Type", image_mime_for_path(name))
                    .body(Cow::Owned(body))
                    .unwrap();
            }
            let body = render_home_page(&app_for_home).into_bytes();
            wry::http::Response::builder()
                .status(200)
                .header("Content-Type", "text/html; charset=utf-8")
                .body(Cow::Owned(body))
                .unwrap()
        })
        .with_download_started_handler(move |source, destination| {
            let suggested = destination
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("download");
            let (directory, ask) = {
                let app = app_for_download.borrow();
                (preference_downloads_directory(&app), app.preferences.ask_download_location)
            };
            let _ = std::fs::create_dir_all(&directory);
            let selected = if ask {
                choose_download_destination(&app_for_download, suggested, &directory)
            } else {
                Some(directory.join(download_filename(suggested)))
            };
            let Some(selected) = selected else { return false; };
            let safe_destination = unique_download_path_in(
                selected.parent().unwrap_or(&directory),
                selected.file_name().and_then(|name| name.to_str()).unwrap_or(suggested),
            );
            *destination = safe_destination.clone();
            assign_download_destination(&app_for_download, &source, safe_destination);
            true
        })
        .with_initialization_script({
            format!(r#"(() => {{
                const token = '{gesture_token}';
                window.__lumenGestures = {gesture_map};
                const currentGestures = () => window.__lumenGestures;
                const post = window.ipc && window.ipc.postMessage.bind(window.ipc);
                let drag = null;
                let suppressContext = false;
                const emit = (direction) => {{
                    const gestures = currentGestures();
                    if (post && gestures[direction] && gestures[direction] !== 'none')
                        post(JSON.stringify({{kind:'browser-gesture',direction,token}}));
                }};
                window.addEventListener('wheel', (event) => {{
                    if (!event.isTrusted || Math.abs(event.deltaX) < 80 || Math.abs(event.deltaX) < Math.abs(event.deltaY) * 1.5) return;
                    const direction = event.deltaX < 0 ? 'left' : 'right';
                    const gestures = currentGestures();
                    if (gestures[direction] && gestures[direction] !== 'none') {{ event.preventDefault(); emit(direction); }}
                }}, {{capture:true, passive:false}});
                window.addEventListener('pointerdown', (event) => {{ if (event.isTrusted && event.button === 2) drag = {{x:event.clientX,y:event.clientY,moved:false}}; }}, true);
                window.addEventListener('pointerup', (event) => {{
                    if (!drag || !event.isTrusted) return;
                    const dx = event.clientX - drag.x, dy = event.clientY - drag.y;
                    drag.moved = Math.hypot(dx,dy) > 48;
                    if (drag.moved) {{
                        event.preventDefault(); event.stopPropagation();
                        suppressContext = true;
                        window.setTimeout(() => {{ suppressContext = false; }}, 250);
                        emit(Math.abs(dx) > Math.abs(dy) ? (dx < 0 ? 'left' : 'right') : (dy < 0 ? 'up' : 'down'));
                    }}
                    drag = null;
                }}, true);
                window.addEventListener('contextmenu', (event) => {{ if (suppressContext) event.preventDefault(); }}, true);
                const openInTab = (event) => {{
                    const link = event.target && event.target.closest
                        ? event.target.closest('a[href]') : null;
                    if (!link) return;
                    const requested = event.button === 1 || event.ctrlKey || event.metaKey || link.target === '_blank';
                    if (!requested || !event.isTrusted) return;
                    event.preventDefault();
                    event.stopPropagation();
                    if (post) post(JSON.stringify({{kind:'open-new-tab',url:link.href}}));
                }};
                document.addEventListener('click', openInTab, true);
                document.addEventListener('auxclick', openInTab, true);
            }})();"#)
        })
        .with_ipc_handler(move |request| {
            let Ok(message) = serde_json::from_str::<serde_json::Value>(request.body()) else {
                return;
            };
            if message.get("kind").and_then(serde_json::Value::as_str) == Some("browser-gesture") {
                if message.get("token").and_then(serde_json::Value::as_str) == Some(gesture_token.as_str()) {
                    if let Some(direction) = message.get("direction").and_then(serde_json::Value::as_str) {
                        apply_browser_gesture(&app_for_ipc, direction);
                    }
                }
                return;
            }
            if message.get("kind").and_then(serde_json::Value::as_str)
                == Some("browser-command")
            {
                if let Some(command) = bridge::parse_trusted(
                    request.body(),
                    request.uri().scheme_str(),
                ) {
                    match command {
                        bridge::BrowserCommand::Navigate { url } => {
                            if allowed_navigation(&url) {
                                with_active(&app_for_ipc, |tab| {
                                    if let Some(view) = tab.view.as_ref() {
                                        let _ = view.load_url(&url);
                                    }
                                });
                            }
                        }
                        bridge::BrowserCommand::CreateTab { url } => {
                            add_tab(&app_for_ipc, url.unwrap_or_else(|| new_tab_url(&app_for_ipc)));
                        }
                        bridge::BrowserCommand::CloseTab { id } => close_tab(&app_for_ipc, id),
                        bridge::BrowserCommand::TogglePinned { id } => toggle_tab_pinned(&app_for_ipc, id),
                        bridge::BrowserCommand::SetTabGroup { id, name } => set_tab_group(&app_for_ipc, id, name),
                        bridge::BrowserCommand::ActivateTab { id } => switch_tab(&app_for_ipc, id),
                        bridge::BrowserCommand::Reload { id } => with_tab(&app_for_ipc, id, |tab| {
                            if let Some(view) = tab.view.as_ref() { let _ = view.reload(); }
                        }),
                        bridge::BrowserCommand::Back { id } => with_tab(&app_for_ipc, id, |tab| {
                            if let Some(view) = tab.view.as_ref() { let _ = view.evaluate_script("history.back();"); }
                        }),
                        bridge::BrowserCommand::Forward { id } => with_tab(&app_for_ipc, id, |tab| {
                            if let Some(view) = tab.view.as_ref() { let _ = view.evaluate_script("history.forward();"); }
                        }),
                        bridge::BrowserCommand::Stop { id } => with_tab(&app_for_ipc, id, |tab| {
                            if let Some(view) = tab.view.as_ref() { let _ = view.evaluate_script("window.stop();"); }
                        }),
                        bridge::BrowserCommand::ToggleDevTools => {}
                        bridge::BrowserCommand::OpenSettings | bridge::BrowserCommand::CloseSettings | bridge::BrowserCommand::OpenMenu => {}
                        bridge::BrowserCommand::OpenDownloads => show_downloads(&app_for_ipc),
                        bridge::BrowserCommand::OpenDownloadsFolder => open_downloads_folder(&app_for_ipc),
                        bridge::BrowserCommand::ChooseDownloadFolder => choose_download_folder(&app_for_ipc),
                        bridge::BrowserCommand::OpenPrivacy => show_privacy(&app_for_ipc),
                        bridge::BrowserCommand::OpenHistory => show_history(&app_for_ipc),
                        bridge::BrowserCommand::OpenBookmarks => show_bookmarks(&app_for_ipc),
                        bridge::BrowserCommand::RestoreClosedTab => reopen_closed_tab(&app_for_ipc),
                        bridge::BrowserCommand::SetSitePermission { site, permission, allowed } => set_site_permission(&app_for_ipc, &site, &permission, allowed),
                        bridge::BrowserCommand::SaveNamedSession { name } => save_named_session(&app_for_ipc, &name),
                        bridge::BrowserCommand::RestoreNamedSession { name } => restore_named_session(&app_for_ipc, &name),
                        bridge::BrowserCommand::DeleteNamedSession { name } => delete_named_session(&app_for_ipc, &name),
                        bridge::BrowserCommand::ClearHistory => {
                            let mut app = app_for_ipc.borrow_mut();
                            app.history.clear();
                            persist_session(&app);
                        }
                        bridge::BrowserCommand::ClearBrowsingData { range } => clear_browsing_data(&app_for_ipc, &range),
                        bridge::BrowserCommand::RemoveBookmark { url } => {
                            let mut app = app_for_ipc.borrow_mut();
                            app.bookmarks.retain(|bookmark| bookmark.url != url);
                            persist_session(&app);
                        }
                        bridge::BrowserCommand::ImportBookmarks { items } => {
                            let mut app = app_for_ipc.borrow_mut();
                            for item in items.into_iter().filter(|item| allowed_navigation(&item.url) && item.title.len() <= 512) {
                                if !app.bookmarks.iter().any(|bookmark| bookmark.url == item.url) {
                                    app.bookmarks.push(item);
                                }
                            }
                            persist_session(&app);
                        }
                        bridge::BrowserCommand::SetProtectionEnabled { enabled } => {
                            let mut app = app_for_ipc.borrow_mut();
                            app.protection_enabled = enabled;
                            refresh_privacy_filters(&app);
                        }
                        bridge::BrowserCommand::SetSiteProtectionException { site, enabled } => {
                            let mut app = app_for_ipc.borrow_mut();
                            if active_site_from_browser(&app).as_deref() == Some(site.as_str()) {
                                if enabled && !app.protection_exceptions.contains(&site) {
                                    app.protection_exceptions.push(site);
                                } else if !enabled {
                                    app.protection_exceptions.retain(|item| item != &site);
                                }
                                refresh_privacy_filters(&app);
                            }
                        }
                        bridge::BrowserCommand::OpenSiteData => show_site_data(&app_for_ipc),
                        bridge::BrowserCommand::CancelDownload { id } => cancel_download(&app_for_ipc, id),
                        bridge::BrowserCommand::RetryDownload { id } => retry_download(&app_for_ipc, id),
                        bridge::BrowserCommand::DismissDownload { id } => dismiss_download(&app_for_ipc, id),
                        bridge::BrowserCommand::OpenDownloadedFile { id } => open_download(&app_for_ipc, id),
                        bridge::BrowserCommand::ShowDownloadFolder { id } => show_download_folder(&app_for_ipc, id),
                        bridge::BrowserCommand::FocusPage | bridge::BrowserCommand::SetChromeFocus { focused: _ } => {}
                        bridge::BrowserCommand::SetChromeHover { area: _, hovered: _ } => {}
                        bridge::BrowserCommand::WindowClose
                        | bridge::BrowserCommand::WindowMinimize
                        | bridge::BrowserCommand::WindowMaximize
                        | bridge::BrowserCommand::WindowDrag => {}
                        bridge::BrowserCommand::PointerTrace { .. } => {}
                        bridge::BrowserCommand::SetPreference { key: _, value: _ }
                        | bridge::BrowserCommand::ChooseWallpaper
                        | bridge::BrowserCommand::RemoveCustomWallpaper { .. } => {}
                    }
                } else {
                    eprintln!("BRIDGE_REJECTED untrusted_origin={:?}", request.uri());
                }
                return;
            }
            if message.get("kind").and_then(serde_json::Value::as_str) != Some("open-new-tab") {
                return;
            }
            let Some(url) = message.get("url").and_then(serde_json::Value::as_str) else {
                return;
            };
            if allowed_navigation(url) {
                add_tab(&app_for_ipc, url.to_string());
            } else {
                app_for_ipc
                    .borrow()
                    .status
                    .set_text("New-tab navigation blocked by the browsing policy");
            }
        })
        .with_on_page_load_handler(move |event, loaded_url| {
            if let wry::PageLoadEvent::Started = event {
                let mut app = app_for_page.borrow_mut();
                if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.loading = true;
                    tab.load_progress = 0.06;
                    if site_key(&tab.state.url) != site_key(&loaded_url) {
                        tab.favicon_data_url = None;
                    }
                }
                if app.active_id == Some(id) {
                    app.status.set_text("Loading…");
                }
                drop(app);
                update_loading_overlay(&app_for_page);
                notify_shell(&app_for_page);
                return;
            }
            if let wry::PageLoadEvent::Finished = event {
                let mut app = app_for_page.borrow_mut();
                let mut https_action = 0_u8;
                if app.https_check_stage > 0 && loaded_url.starts_with("https://") {
                    eprintln!("HTTPS_LOAD url={loaded_url}");
                    https_action = match app.https_check_stage {
                        1 => {
                            app.https_check_stage = 2;
                            1
                        }
                        2 => {
                            app.https_check_stage = 3;
                            2
                        }
                        3 => {
                            app.https_check_stage = 4;
                            3
                        }
                        4 => {
                            app.https_check_stage = 5;
                            eprintln!("HTTPS_CHECK complete back_reload=true");
                            0
                        }
                        _ => 0,
                    };
                }
                if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.loading = false;
                    tab.load_progress = 1.0;
                    tab.state.url = loaded_url.clone();
                    tab.state.residency = TabResidency::Live;
                }
                if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.url = loaded_url.clone();
                    tab.residency = TabResidency::Live;
                }
                let title = app
                    .tabs
                    .iter()
                    .find(|tab| tab.id == id)
                    .map(|tab| tab.state.title.clone())
                    .unwrap_or_else(|| loaded_url.clone());
                if !loaded_url.starts_with("lumen://")
                    && app
                        .history
                        .last()
                        .is_none_or(|entry| entry.url != loaded_url)
                {
                    let visited_at = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|duration| duration.as_secs())
                        .unwrap_or_default();
                    app.history.push(HistoryEntry {
                        title,
                        url: loaded_url.clone(),
                        visited_at,
                    });
                    if app.history.len() > 500 {
                        let excess = app.history.len() - 500;
                        app.history.drain(0..excess);
                    }
                }
                persist_session(&app);
                if app.active_id == Some(id) {
                    app.address.set_text(&loaded_url);
                    app.status.set_text(if loaded_url.starts_with("https://") {
                        "Loaded HTTPS page"
                    } else {
                        "Loaded controlled fixture"
                    });
                }
                if https_action != 0 {
                    if let Some(view) = app
                        .tabs
                        .iter()
                        .find(|tab| tab.id == id)
                        .and_then(|tab| tab.view.as_ref())
                    {
                        match https_action {
                            1 => {
                                let _ = view.evaluate_script(
                                    "(() => { const a=document.querySelector('a[href]'); if (a) a.click(); })()",
                                );
                            }
                            2 => {
                                let _ = view.evaluate_script("history.back();");
                            }
                            3 => {
                                let _ = view.reload();
                            }
                            _ => {}
                        }
                    }
                }
                drop(app);
                update_loading_overlay(&app_for_page);
                notify_shell(&app_for_page);
            }
        })
        .with_document_title_changed_handler(move |title| {
            let mut app = app_for_title.borrow_mut();
            if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
                tab.state.title = title.clone();
                tab.tab_button.set_label(&title);
            }
            if title.starts_with("ORIGIN_") {
                eprintln!("SECURITY_{title}");
            }
            if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
                tab.title = title;
            }
            persist_session(&app);
            drop(app);
            notify_shell(&app_for_title);
        })
        .with_navigation_handler(move |candidate| {
            if std::env::var_os("LUMEN_PREVIEW").is_some() {
                eprintln!("NAVIGATION_REQUEST url={candidate}");
            }
            let from_remote = {
                let app = app_for_nav.borrow();
                app.active_id
                    .and_then(|active| app.tabs.iter().find(|tab| tab.id == active))
                    .map(|tab| {
                        tab.state.url.starts_with("http://")
                            || tab.state.url.starts_with("https://")
                    })
                    .unwrap_or(false)
            };
            let allowed = allowed_navigation(&candidate)
                && !(from_remote && candidate.starts_with("file://"));
            if !allowed {
                eprintln!("NAVIGATION_DENIED url={candidate}");
                app_for_nav
                    .borrow()
                    .status
                    .set_text("Navigation denied: local fixtures only");
            }
            allowed
        })
        .with_new_window_req_handler(|candidate, _| {
            eprintln!("NEW_WINDOW_DENIED url={candidate}");
            NewWindowResponse::Deny
        })
        .build_gtk(content)
        .expect("create WebKitGTK tab view");
    let native = view.webview();
    let app_for_progress = Rc::clone(browser);
    native.connect_estimated_load_progress_notify(move |webview| {
        let progress = webview.estimated_load_progress();
        let changed = {
            let mut app = app_for_progress.borrow_mut();
            if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
                if tab.loading && (tab.load_progress - progress).abs() >= 0.01 {
                    tab.load_progress = progress;
                    app.active_id == Some(id)
                } else {
                    false
                }
            } else {
                false
            }
        };
        if changed {
            update_loading_overlay(&app_for_progress);
        }
    });
    let app_for_hover = Rc::clone(browser);
    native.connect_mouse_target_changed(move |_, hit, _| {
        let link = if hit.context_is_link() {
            hit.link_uri().map(|url| url.to_string())
        } else {
            None
        };
        let preview = {
            let app = app_for_hover.borrow();
            if app.active_id == Some(id) {
                app.hovered_link.clone()
            } else {
                None
            }
        };
        if let Some(preview) = preview {
            if let Some(link) = link {
                if preview.text().as_str() != link {
                    preview.set_text(&link);
                    preview.set_tooltip_text(Some(&link));
                }
                preview.show();
            } else {
                preview.hide();
            }
        }
    });
    if let Some(context) = native.context() {
        context.set_favicon_database_directory(None);
        let app = Rc::clone(browser);
        context.connect_download_started(move |_, download| track_download(&app, download));
    }
    let app_for_favicon = Rc::clone(browser);
    native.connect_favicon_notify(move |webview| {
        let favicon_data_url = webview.favicon().and_then(|surface| {
            let mut png = Vec::new();
            surface.write_to_png(&mut png).ok()?;
            Some(format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(png)
            ))
        });
        let mut app = app_for_favicon.borrow_mut();
        if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.favicon_data_url = favicon_data_url;
        }
        drop(app);
        notify_shell(&app_for_favicon);
    });
    native.set_zoom_level(zoom_for_url(browser, url));
    let app_for_permissions = Rc::clone(browser);
    native.connect_permission_request(move |view, request| {
        let site = view.uri().and_then(|url| site_key(&url));
        let app = app_for_permissions.borrow();
        let permitted = site.is_some_and(|site| {
            let allowed = |name: &str| app.site_permissions.iter().any(|item|
                item.site == site && item.permission == name && item.allowed
            );
            if request.is::<GeolocationPermissionRequest>() {
                allowed("location")
            } else if request.is::<NotificationPermissionRequest>() {
                allowed("notifications")
            } else if let Ok(media) = request.clone().downcast::<UserMediaPermissionRequest>() {
                (!media.is_for_audio_device() || allowed("microphone"))
                    && (!media.is_for_video_device() || allowed("camera"))
                    && (media.is_for_audio_device() || media.is_for_video_device())
            } else {
                false
            }
        });
        if permitted { request.allow(); } else { request.deny(); }
        eprintln!("PERMISSION_{}", if permitted { "GRANTED" } else { "DENIED" });
        true
    });
    native.connect_load_failed_with_tls_errors(|_, uri, _, errors| {
        eprintln!("TLS_REJECTED uri={uri} errors={errors:?}");
        false
    });
    if std::env::var_os("LUMEN_PREVIEW").is_some() {
        if let Some(context) = native.context() {
            eprintln!("WEBKIT_SANDBOX enabled={}", context.is_sandbox_enabled());
        }
    }
    let privacy_for_url = {
        let app = browser.borrow();
        app.protection_enabled
            && !site_key(url).is_some_and(|site| app.protection_exceptions.contains(&site))
    };
    if privacy_for_url {
        install_controlled_privacy_filter(&native);
    }
    if url != lumen_browser::SETTINGS_PAGE_URL {
        let _ = view.load_url(url);
    }
    view
}

const CONTROLLED_FILTER: &str = r#"[
  {"trigger":{"url-filter":"tracker","resource-type":["script","image","raw"]},"action":{"type":"block"}}
]"#;

unsafe extern "C" fn privacy_filter_saved(
    source_object: *mut gobject_sys::GObject,
    result: *mut gio_sys::GAsyncResult,
    user_data: glib::ffi::gpointer,
) {
    let manager = Box::from_raw(user_data as *mut webkit2gtk::UserContentManager);
    let mut error = ptr::null_mut();
    let filter = webkit_ffi::webkit_user_content_filter_store_save_finish(
        source_object as *mut webkit_ffi::WebKitUserContentFilterStore,
        result,
        &mut error,
    );
    if !filter.is_null() {
        webkit_ffi::webkit_user_content_manager_add_filter(manager.to_glib_none().0, filter);
        webkit_ffi::webkit_user_content_filter_unref(filter);
    } else {
        eprintln!("PRIVACY_FILTER_FAILED");
    }
    if !error.is_null() {
        glib::ffi::g_error_free(error);
    }
}

fn install_controlled_privacy_filter(native: &webkit2gtk::WebView) {
    let Some(manager) = native.user_content_manager() else {
        eprintln!("PRIVACY_FILTER_UNAVAILABLE");
        return;
    };
    let filter_dir = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("lumen-cache"))
        .join("lumen-browser/filters");
    let _ = std::fs::create_dir_all(&filter_dir);
    let Some(path) = filter_dir.to_str() else {
        return;
    };
    let Ok(path) = std::ffi::CString::new(path) else {
        return;
    };
    let Ok(identifier) = std::ffi::CString::new("lumen-controlled-tracker") else {
        return;
    };
    let bytes = glib::Bytes::from_static(CONTROLLED_FILTER.as_bytes());
    unsafe {
        let store = webkit_ffi::webkit_user_content_filter_store_new(path.as_ptr());
        if store.is_null() {
            eprintln!("PRIVACY_FILTER_UNAVAILABLE");
            return;
        }
        webkit_ffi::webkit_user_content_filter_store_save(
            store,
            identifier.as_ptr(),
            bytes.to_glib_none().0,
            ptr::null_mut(),
            Some(privacy_filter_saved),
            Box::into_raw(Box::new(manager)) as glib::ffi::gpointer,
        );
    }
}

fn active_site(browser: &Rc<RefCell<Browser>>) -> Option<String> {
    active_site_from_browser(&browser.borrow())
}

fn active_site_from_browser(browser: &Browser) -> Option<String> {
    browser
        .active_id
        .and_then(|id| browser.tabs.iter().find(|tab| tab.id == id))
        .and_then(|tab| site_key(&tab.state.url))
}

fn site_key(url: &str) -> Option<String> {
    let after_scheme = url.split_once("://")?.1;
    Some(after_scheme.split('/').next()?.to_ascii_lowercase())
}

fn refresh_privacy_filters(browser: &Browser) {
    for tab in &browser.tabs {
        let Some(view) = tab.view.as_ref() else {
            continue;
        };
        let Some(manager) = view.webview().user_content_manager() else {
            continue;
        };
        manager.remove_all_filters();
        let exempt = site_key(&tab.state.url)
            .is_some_and(|site| browser.protection_exceptions.contains(&site));
        if browser.protection_enabled && !exempt {
            install_controlled_privacy_filter(&view.webview());
        }
    }
}

fn discard_oldest_background(browser: &Rc<RefCell<Browser>>) {
    let app = browser.borrow();
    let id = app
        .tabs
        .iter()
        .find(|tab| tab.id != app.active_id.unwrap_or(0) && tab.view.is_some())
        .map(|tab| tab.id);
    let Some(id) = id else {
        app.status.set_text("No eligible live background tab");
        return;
    };
    drop(app);
    discard_tab(browser, id, &format!("Discarded inactive tab {}", id));
}

fn discard_tab(browser: &Rc<RefCell<Browser>>, id: u64, message: &str) {
    let mut app = browser.borrow_mut();
    app.find_connected.remove(&id);
    let content = app.content.clone();
    let mut removed_view = None;
    if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
        removed_view = tab.view.take();
        tab.state.residency = TabResidency::Discarded;
    }
    if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
        tab.residency = TabResidency::Discarded;
    }
    persist_session(&app);
    app.status.set_text(message);
    drop(app);
    if let Some(view) = removed_view {
        content.remove(&view.webview());
    }
    notify_shell(browser);
}
fn close_tab(browser: &Rc<RefCell<Browser>>, id: u64) {
    if browser.borrow().settings_open {
        close_settings(browser);
    }
    let mut app = browser.borrow_mut();
    if app.tabs.len() == 1 {
        app.status.set_text("Cannot close the final tab");
        return;
    }
    let index = match app.tabs.iter().position(|tab| tab.id == id) {
        Some(index) => index,
        None => return,
    };
    let was_active = app.active_id == Some(id);
    let closed = app.tabs.remove(index);
    app.find_connected.remove(&id);
    app.closed_tabs.push(ClosedTabEntry {
        title: closed.state.title.clone(),
        url: closed.state.url.clone(),
        pinned: closed.state.pinned,
        group: closed.state.group.clone(),
    });
    if app.closed_tabs.len() > 20 {
        app.closed_tabs.remove(0);
    }
    app.session.close_tab(index);
    persist_session(&app);
    let replacement = was_active.then(|| app.tabs[index.saturating_sub(1)].id);
    let content = app.content.clone();
    let tab_bar = app.tab_bar.clone();
    drop(app);
    if let Some(view) = closed.view {
        content.remove(&view.webview());
    }
    tab_bar.remove(&closed.tab_container);
    if let Some(replacement) = replacement {
        switch_tab(browser, replacement);
    } else {
        notify_shell(browser);
    }
}

fn close_active_tab(browser: &Rc<RefCell<Browser>>) {
    // Snapshot the ID in its own scope: keeping the temporary immutable
    // RefCell borrow alive through `close_tab` panics when it borrows mutably.
    let active_id = { browser.borrow().active_id };
    if let Some(id) = active_id {
        close_tab(browser, id);
    }
}

fn toggle_tab_pinned(browser: &Rc<RefCell<Browser>>, id: u64) {
    {
        let mut app = browser.borrow_mut();
        let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) else {
            return;
        };
        tab.state.pinned = !tab.state.pinned;
        let state = tab.state.clone();
        if let Some(saved) = app.session.tabs.iter_mut().find(|saved| saved.id == id) {
            *saved = state;
        }
        persist_session(&app);
    }
    notify_shell(browser);
}

fn set_tab_group(browser: &Rc<RefCell<Browser>>, id: u64, name: Option<String>) {
    {
        let mut app = browser.borrow_mut();
        let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) else {
            return;
        };
        if assign_tab_group(&mut tab.state, name).is_err() {
            app.status
                .set_text("Group names must be 1–32 printable characters");
            return;
        }
        let state = tab.state.clone();
        if let Some(saved) = app.session.tabs.iter_mut().find(|saved| saved.id == id) {
            *saved = state;
        }
        persist_session(&app);
    }
    notify_shell(browser);
}
fn with_active(browser: &Rc<RefCell<Browser>>, action: impl FnOnce(&Tab)) {
    let app = browser.borrow();
    if let Some(id) = app.active_id {
        if let Some(tab) = app.tabs.iter().find(|tab| tab.id == id) {
            action(tab);
        }
    }
}

fn native_view_for_tab(browser: &Rc<RefCell<Browser>>, id: u64) -> Option<webkit2gtk::WebView> {
    let app = browser.borrow();
    app.tabs
        .iter()
        .find(|tab| tab.id == id)
        .and_then(|tab| tab.view.as_ref())
        .map(|view| view.webview().clone())
}

fn focus_active_page(browser: &Rc<RefCell<Browser>>) {
    let (active, settings_open, shell_views) = {
        let app = browser.borrow();
        (app.active_id, app.settings_open, app.shell_views.clone())
    };
    let view = if settings_open {
        shell_views.and_then(|views| views.borrow().get(2).map(|view| view.webview().clone()))
    } else {
        active.and_then(|id| native_view_for_tab(browser, id))
    };
    if let Some(view) = view {
        gtk::glib::idle_add_local_once(move || {
            if view.is_visible() {
                view.grab_focus();
            }
        });
    }
}

fn with_tab(browser: &Rc<RefCell<Browser>>, id: u64, action: impl FnOnce(&Tab)) {
    let app = browser.borrow();
    if let Some(tab) = app.tabs.iter().find(|tab| tab.id == id) {
        action(tab);
    }
}
fn navigate_from_address(browser: &Rc<RefCell<Browser>>) {
    let (input, provider) = {
        let app = browser.borrow();
        (app.address.text().to_string(), app.search_provider.clone())
    };
    let address = match normalize_address(&input, &provider) {
        Ok(address) => address,
        Err(message) => {
            browser.borrow().status.set_text(&message);
            return;
        }
    };
    if address == lumen_browser::SETTINGS_PAGE_URL {
        open_settings(browser);
        return;
    }
    if !allowed_navigation(&address) {
        browser.borrow().status.set_text(if network_enabled() {
            "Navigation blocked: only HTTPS and localhost are allowed"
        } else {
            "Browsing profile disabled: use --profile for HTTPS"
        });
        return;
    }
    browser.borrow().status.set_text("Loading…");
    if browser.borrow().settings_open {
        close_settings(browser);
    }
    let active_id = browser.borrow().active_id;
    if let Some(view) = active_id.and_then(|id| native_view_for_tab(browser, id)) {
        view.load_uri(&address);
    }
    focus_active_page(browser);
}
fn allowed_navigation(url: &str) -> bool {
    if url == lumen_browser::HOME_PAGE_URL
        || url == "lumen://home/"
        || url == lumen_browser::SETTINGS_PAGE_URL
        || url == "lumen://settings/"
    {
        return true;
    }
    if url.starts_with("file://") {
        let candidate = PathBuf::from(url.trim_start_matches("file://"));
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        return std::fs::canonicalize(candidate)
            .ok()
            .zip(std::fs::canonicalize(fixture_root).ok())
            .is_some_and(|(candidate, root)| candidate.starts_with(root));
    }
    if url.starts_with("https://") {
        return std::env::var("LUMEN_PREVIEW").as_deref() == Ok("1")
            && std::env::var("LUMEN_ENABLE_NETWORK").is_ok();
    }
    (url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost"))
        && std::env::var("LUMEN_PREVIEW").as_deref() == Ok("1")
        && std::env::var("LUMEN_ENABLE_NETWORK").is_ok()
}
fn fixture_url(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    format!("file://{}", path.display())
}

fn persist_session(browser: &Browser) {
    let path = data_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let data = PersistentData {
        session: browser.session.clone(),
        bookmarks: browser.bookmarks.clone(),
        history: browser.history.clone(),
        search_provider: browser.search_provider.clone(),
        preferences: browser.preferences.clone(),
        recently_closed: browser.closed_tabs.clone(),
        named_sessions: browser.named_sessions.clone(),
        site_permissions: browser.site_permissions.clone(),
    };
    let _ = save_data_atomic(&path, &data);
}

fn data_path() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"))
                .join(".local/state/lumen-browser")
        })
        .join("lumen-browser-state.json")
}

fn load_data() -> Option<PersistentData> {
    let input = std::fs::read_to_string(data_path()).ok()?;
    lumen_browser::decode_data(&input).ok()
}
