use super::*;

pub(super) fn search_home_url(search_provider: &str) -> String {
    if let Some(rest) = search_provider.strip_prefix("https://") {
        if let Some(host) = rest.split('/').next().filter(|h| !h.is_empty()) {
            return format!("https://{host}/");
        }
    }
    "https://duckduckgo.com/".into()
}

pub(super) fn new_tab_url(_browser: &Rc<RefCell<Browser>>) -> String {
    if network_enabled() {
        lumen_browser::HOME_PAGE_URL.to_string()
    } else {
        fixture_url("page-b.html")
    }
}

pub(super) fn network_enabled() -> bool {
    std::env::var("LUMEN_PREVIEW").as_deref() == Ok("1")
        && std::env::var_os("LUMEN_ENABLE_NETWORK").is_some()
}

pub(super) fn add_tab(browser: &Rc<RefCell<Browser>>, url: String) {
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

pub(super) fn add_metadata_tab(browser: &Rc<RefCell<Browser>>, mut state: TabState) {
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

pub(super) fn switch_tab(browser: &Rc<RefCell<Browser>>, id: u64) {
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

pub(super) fn maybe_auto_reclaim(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn discard_oldest_background(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn discard_tab(browser: &Rc<RefCell<Browser>>, id: u64, message: &str) {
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
pub(super) fn close_tab(browser: &Rc<RefCell<Browser>>, id: u64) {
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

pub(super) fn close_active_tab(browser: &Rc<RefCell<Browser>>) {
    // Snapshot the ID in its own scope: keeping the temporary immutable
    // RefCell borrow alive through `close_tab` panics when it borrows mutably.
    let active_id = { browser.borrow().active_id };
    if let Some(id) = active_id {
        close_tab(browser, id);
    }
}

pub(super) fn toggle_tab_pinned(browser: &Rc<RefCell<Browser>>, id: u64) {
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

pub(super) fn set_tab_group(browser: &Rc<RefCell<Browser>>, id: u64, name: Option<String>) {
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
pub(super) fn with_active(browser: &Rc<RefCell<Browser>>, action: impl FnOnce(&Tab)) {
    let app = browser.borrow();
    if let Some(id) = app.active_id {
        if let Some(tab) = app.tabs.iter().find(|tab| tab.id == id) {
            action(tab);
        }
    }
}

pub(super) fn native_view_for_tab(
    browser: &Rc<RefCell<Browser>>,
    id: u64,
) -> Option<webkit2gtk::WebView> {
    let app = browser.borrow();
    app.tabs
        .iter()
        .find(|tab| tab.id == id)
        .and_then(|tab| tab.view.as_ref())
        .map(|view| view.webview().clone())
}

pub(super) fn focus_active_page(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn with_tab(browser: &Rc<RefCell<Browser>>, id: u64, action: impl FnOnce(&Tab)) {
    let app = browser.borrow();
    if let Some(tab) = app.tabs.iter().find(|tab| tab.id == id) {
        action(tab);
    }
}
