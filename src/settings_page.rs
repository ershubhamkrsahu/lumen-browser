use super::*;

pub(super) fn show_settings(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn set_chrome_theme(dark: bool) {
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

pub(super) fn show_about() {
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
            "Lumen Browser {}\nWebKitGTK {major}.{minor}.{micro}\nRenderer sandbox: forced and verified at startup",
            env!("CARGO_PKG_VERSION")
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
