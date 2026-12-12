use super::*;

pub(super) fn open_settings(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "settings".into();
    open_page_panel(browser);
}

pub(super) fn open_page_panel(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn close_settings(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn broadcast_shell_state(
    browser: &Rc<RefCell<Browser>>,
    views: &Rc<RefCell<Vec<WebView>>>,
) {
    let payload =
        serde_json::to_string(&shell_state(&browser.borrow())).unwrap_or_else(|_| "{}".into());
    let script = format!("window.dispatchEvent(new CustomEvent('lumen-state',{{detail:{{kind:'state',state:{payload}}}}}));");
    for view in views.borrow().iter() {
        let _ = view.evaluate_script(&script);
    }
}

pub(super) fn update_loading_overlay(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn mark_tab_loading(browser: &Rc<RefCell<Browser>>, id: u64) {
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

pub(super) fn notify_shell(browser: &Rc<RefCell<Browser>>) {
    let views = browser.borrow().shell_views.clone();
    if let Some(views) = views {
        broadcast_shell_state(browser, &views);
    }
}
