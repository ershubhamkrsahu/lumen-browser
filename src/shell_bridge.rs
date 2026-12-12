use super::*;

pub(super) fn build_shell_view(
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

pub(super) fn apply_shell_command(browser: &Rc<RefCell<Browser>>, command: bridge::BrowserCommand) {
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
        bridge::BrowserCommand::SetSitePermission {
            site,
            permission,
            allowed,
        } => set_site_permission(browser, &site, &permission, allowed),
        bridge::BrowserCommand::SaveNamedSession { name } => save_named_session(browser, &name),
        bridge::BrowserCommand::RestoreNamedSession { name } => {
            restore_named_session(browser, &name)
        }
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
            for item in items
                .into_iter()
                .filter(|item| allowed_navigation(&item.url) && item.title.len() <= 512)
            {
                if !app
                    .bookmarks
                    .iter()
                    .any(|bookmark| bookmark.url == item.url)
                {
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
            super::preference_commands::set_preference_command(browser, key, value);
        }
    }
}
