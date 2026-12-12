use super::*;

pub(super) fn show_main_menu(browser: &Rc<RefCell<Browser>>, _anchor: &gtk::Button) {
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

pub(super) fn handle_shortcut(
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

pub(super) fn native_shortcut_matches(event: &gtk::gdk::EventKey, shortcut: &str) -> bool {
    let parts: Vec<_> = shortcut.split('+').collect();
    let state = event.state();
    let key = event.keyval().name().unwrap_or_default();
    let wants_ctrl = parts.iter().any(|part| part.eq_ignore_ascii_case("ctrl"));
    let wants_alt = parts.iter().any(|part| part.eq_ignore_ascii_case("alt"));
    let wants_shift = parts.iter().any(|part| part.eq_ignore_ascii_case("shift"));
    let modifiers_match = wants_ctrl == state.contains(gtk::gdk::ModifierType::CONTROL_MASK)
        && wants_alt == state.contains(gtk::gdk::ModifierType::MOD1_MASK)
        && wants_shift == state.contains(gtk::gdk::ModifierType::SHIFT_MASK);
    modifiers_match
        && parts
            .last()
            .is_some_and(|key_part| key_part.eq_ignore_ascii_case(&key))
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

pub(super) fn open_tab_search(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn open_find(browser: &Rc<RefCell<Browser>>) {
    let ui = browser.borrow().find_ui.clone();
    let Some(ui) = ui else { return };
    ui.active_tab.set(browser.borrow().active_id);
    ui.host.show_all();
    ui.entry.set_text("");
    ui.count.set_text("0 matches");
    ui.entry.grab_focus();
}

pub(super) fn close_find(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn perform_find(browser: &Rc<RefCell<Browser>>, previous: bool) {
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
