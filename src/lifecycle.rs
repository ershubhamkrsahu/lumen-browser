use super::*;

pub(super) fn run() -> wry::Result<()> {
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

pub(super) fn open_private_window() {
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
