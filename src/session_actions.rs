use super::*;

pub(super) fn toggle_bookmark(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn reopen_closed_tab(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn save_named_session(browser: &Rc<RefCell<Browser>>, requested_name: &str) {
    let name = requested_name.trim();
    if name.is_empty() || name.chars().count() > 40 || name.chars().any(char::is_control) {
        return;
    }
    let mut app = browser.borrow_mut();
    let tabs = app
        .tabs
        .iter()
        .map(|tab| ClosedTabEntry {
            title: tab.state.title.clone(),
            url: tab.state.url.clone(),
            pinned: tab.state.pinned,
            group: tab.state.group.clone(),
        })
        .collect::<Vec<_>>();
    if tabs.is_empty() {
        return;
    }
    if let Some(existing) = app
        .named_sessions
        .iter_mut()
        .find(|session| session.name == name)
    {
        existing.tabs = tabs;
    } else {
        if app.named_sessions.len() >= 20 {
            app.named_sessions.remove(0);
        }
        app.named_sessions.push(NamedSession {
            name: name.to_string(),
            tabs,
        });
    }
    persist_session(&app);
    drop(app);
    notify_shell(browser);
}

pub(super) fn restore_named_session(browser: &Rc<RefCell<Browser>>, name: &str) {
    let tabs = browser
        .borrow()
        .named_sessions
        .iter()
        .find(|session| session.name == name)
        .map(|session| session.tabs.clone())
        .unwrap_or_default();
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

pub(super) fn delete_named_session(browser: &Rc<RefCell<Browser>>, name: &str) {
    let mut app = browser.borrow_mut();
    app.named_sessions.retain(|session| session.name != name);
    persist_session(&app);
    drop(app);
    notify_shell(browser);
}

pub(super) fn apply_browser_gesture(browser: &Rc<RefCell<Browser>>, direction: &str) {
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
        "back" => {
            if let Some(id) = active.and_then(|id| native_view_for_tab(browser, id).map(|_| id)) {
                if let Some(view) = native_view_for_tab(browser, id) {
                    view.go_back();
                }
            }
        }
        "forward" => {
            if let Some(id) = active.and_then(|id| native_view_for_tab(browser, id).map(|_| id)) {
                if let Some(view) = native_view_for_tab(browser, id) {
                    view.go_forward();
                }
            }
        }
        "reload" => {
            if let Some(id) = active {
                mark_tab_loading(browser, id);
                if let Some(view) = native_view_for_tab(browser, id) {
                    view.reload();
                }
            }
        }
        "newTab" => add_tab(browser, new_tab_url(browser)),
        "closeTab" => {
            if let Some(id) = active {
                close_tab(browser, id);
            }
        }
        "restoreClosedTab" => reopen_closed_tab(browser),
        _ => {}
    }
}

pub(super) fn gesture_ipc_token() -> String {
    let mut bytes = [0_u8; 16];
    let mut random = std::fs::File::open("/dev/urandom").expect("system random source");
    std::io::Read::read_exact(&mut random, &mut bytes).expect("read gesture token");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(super) fn valid_keyboard_shortcut(value: &str) -> bool {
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
    has_primary
        && valid_modifiers
        && !key.is_empty()
        && key.chars().all(|ch| ch.is_ascii_alphanumeric())
}
