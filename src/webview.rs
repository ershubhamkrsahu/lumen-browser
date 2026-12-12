use super::*;

// Keep builder setup and callback registration together to preserve capture lifetimes and signal order.
pub(super) fn build_view(
    browser: &Rc<RefCell<Browser>>,
    id: u64,
    url: &str,
    content: &gtk::Box,
) -> WebView {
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
                let wheelAccum = 0;
                let wheelTimer = 0;
                let wheelFired = false;
                let touchStart = null;
                const labels = {{left:'Back', right:'Forward', up:'New tab', down:'Close tab'}};
                const toast = document.createElement('div');
                toast.id = 'lumen-gesture-toast';
                toast.setAttribute('aria-live', 'polite');
                const toastStyle = document.createElement('style');
                toastStyle.textContent = '#lumen-gesture-toast{{position:fixed;left:50%;bottom:28px;z-index:2147483647;transform:translate(-50%,10px);padding:8px 14px;border-radius:999px;background:rgba(14,15,17,.86);color:#f4f5f6;font:600 13px/1 system-ui,sans-serif;letter-spacing:.01em;box-shadow:0 10px 30px rgba(0,0,0,.35);opacity:0;pointer-events:none;transition:opacity 140ms ease,transform 140ms ease;backdrop-filter:blur(12px)}}#lumen-gesture-toast.show{{opacity:1;transform:translate(-50%,0)}}';
                (document.head || document.documentElement).appendChild(toastStyle);
                (document.body || document.documentElement).appendChild(toast);
                let toastTimer = 0;
                const flash = (direction) => {{
                    toast.textContent = labels[direction] || 'Gesture';
                    toast.classList.add('show');
                    clearTimeout(toastTimer);
                    toastTimer = setTimeout(() => toast.classList.remove('show'), 700);
                }};
                const emit = (direction) => {{
                    const gestures = currentGestures();
                    if (post && gestures[direction] && gestures[direction] !== 'none') {{
                        flash(direction);
                        post(JSON.stringify({{kind:'browser-gesture',direction,token}}));
                    }}
                }};
                window.addEventListener('wheel', (event) => {{
                    if (!event.isTrusted) return;
                    const dx = event.deltaX;
                    if (Math.abs(dx) < 1 || Math.abs(dx) < Math.abs(event.deltaY) * 1.15) {{
                        wheelAccum = 0;
                        return;
                    }}
                    const direction = dx < 0 ? 'left' : 'right';
                    const gestures = currentGestures();
                    if (!gestures[direction] || gestures[direction] === 'none') return;
                    if (wheelFired) {{ event.preventDefault(); return; }}
                    wheelAccum += dx;
                    clearTimeout(wheelTimer);
                    wheelTimer = setTimeout(() => {{ wheelAccum = 0; wheelFired = false; }}, 260);
                    if (Math.abs(wheelAccum) > 90) {{
                        wheelFired = true;
                        wheelAccum = 0;
                        event.preventDefault();
                        emit(direction);
                    }}
                }}, {{capture:true, passive:false}});
                window.addEventListener('pointerdown', (event) => {{
                    if (event.isTrusted && event.button === 2) drag = {{x:event.clientX, y:event.clientY, moved:false}};
                }}, true);
                window.addEventListener('pointermove', (event) => {{
                    if (!drag || !event.isTrusted) return;
                    if (Math.hypot(event.clientX - drag.x, event.clientY - drag.y) > 14) drag.moved = true;
                }}, true);
                window.addEventListener('pointerup', (event) => {{
                    if (!drag || !event.isTrusted) return;
                    const dx = event.clientX - drag.x, dy = event.clientY - drag.y;
                    const moved = drag.moved || Math.hypot(dx, dy) > 48;
                    if (moved) {{
                        event.preventDefault();
                        event.stopPropagation();
                        suppressContext = true;
                        setTimeout(() => {{ suppressContext = false; }}, 400);
                        emit(Math.abs(dx) > Math.abs(dy) ? (dx < 0 ? 'left' : 'right') : (dy < 0 ? 'up' : 'down'));
                    }}
                    drag = null;
                }}, true);
                window.addEventListener('contextmenu', (event) => {{
                    if (suppressContext || (drag && drag.moved)) {{
                        event.preventDefault();
                        event.stopPropagation();
                    }}
                }}, true);
                window.addEventListener('touchstart', (event) => {{
                    if (!event.isTrusted || event.touches.length !== 1) return;
                    const touch = event.touches[0];
                    touchStart = {{x:touch.clientX, y:touch.clientY}};
                }}, {{capture:true, passive:true}});
                window.addEventListener('touchend', (event) => {{
                    if (!touchStart || !event.isTrusted) return;
                    const touch = event.changedTouches[0];
                    const dx = touch.clientX - touchStart.x, dy = touch.clientY - touchStart.y;
                    touchStart = null;
                    if (Math.hypot(dx, dy) < 64) return;
                    emit(Math.abs(dx) > Math.abs(dy) ? (dx < 0 ? 'left' : 'right') : (dy < 0 ? 'up' : 'down'));
                }}, {{capture:true, passive:true}});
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
    {
        let swipe = gtk::GestureSwipe::new(&native);
        swipe.set_propagation_phase(gtk::PropagationPhase::Capture);
        let last_swipe = Rc::new(std::cell::Cell::new((0.0_f64, 0.0_f64)));
        {
            let last_swipe = Rc::clone(&last_swipe);
            swipe.connect_swipe(move |gesture, vx, vy| {
                last_swipe.set((vx, vy));
                if vx.abs() > 300.0 && vx.abs() > vy.abs() * 1.4 {
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                }
            });
        }
        let app_for_swipe = Rc::clone(browser);
        swipe.connect_end(move |gesture, _| {
            let (vx, vy) = last_swipe.get();
            let threshold = 300.0;
            if vx.abs() >= vy.abs() && vx.abs() > threshold {
                apply_browser_gesture(&app_for_swipe, if vx < 0.0 { "left" } else { "right" });
                gesture.set_state(gtk::EventSequenceState::Claimed);
            } else if vy.abs() > threshold {
                apply_browser_gesture(&app_for_swipe, if vy < 0.0 { "up" } else { "down" });
                gesture.set_state(gtk::EventSequenceState::Claimed);
            }
        });
    }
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
            let allowed = |name: &str| {
                app.site_permissions
                    .iter()
                    .any(|item| item.site == site && item.permission == name && item.allowed)
            };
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
        if permitted {
            request.allow();
        } else {
            request.deny();
        }
        eprintln!(
            "PERMISSION_{}",
            if permitted { "GRANTED" } else { "DENIED" }
        );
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
