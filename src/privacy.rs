use super::*;

pub(super) fn set_site_permission(
    browser: &Rc<RefCell<Browser>>,
    site: &str,
    permission: &str,
    allowed: bool,
) {
    if !matches!(
        permission,
        "camera" | "microphone" | "location" | "notifications"
    ) {
        return;
    }
    let mut app = browser.borrow_mut();
    if active_site_from_browser(&app).as_deref() != Some(site) {
        return;
    }
    if let Some(existing) = app
        .site_permissions
        .iter_mut()
        .find(|item| item.site == site && item.permission == permission)
    {
        existing.allowed = allowed;
    } else {
        app.site_permissions.push(SitePermission {
            site: site.to_string(),
            permission: permission.to_string(),
            allowed,
        });
    }
    persist_session(&app);
    drop(app);
    notify_shell(browser);
}

pub(super) fn show_site_data(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn clear_browsing_data(browser: &Rc<RefCell<Browser>>, range: &str) {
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
            app.history
                .retain(|entry| entry.visited_at > 1_000_000_000 && entry.visited_at < cutoff);
        }
        persist_session(&app);
    }
    let types = WebsiteDataTypes::COOKIES
        | WebsiteDataTypes::LOCAL_STORAGE
        | WebsiteDataTypes::SESSION_STORAGE
        | WebsiteDataTypes::INDEXEDDB_DATABASES
        | WebsiteDataTypes::DISK_CACHE;
    let manager = browser.borrow().tabs.iter().find_map(|tab| {
        tab.view
            .as_ref()
            .and_then(|view| view.webview().website_data_manager())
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

pub(super) fn show_privacy(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "privacy".into();
    open_page_panel(browser);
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

pub(super) fn install_controlled_privacy_filter(native: &webkit2gtk::WebView) {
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

pub(super) fn active_site_from_browser(browser: &Browser) -> Option<String> {
    browser
        .active_id
        .and_then(|id| browser.tabs.iter().find(|tab| tab.id == id))
        .and_then(|tab| site_key(&tab.state.url))
}

pub(super) fn site_key(url: &str) -> Option<String> {
    let after_scheme = url.split_once("://")?.1;
    Some(after_scheme.split('/').next()?.to_ascii_lowercase())
}

pub(super) fn refresh_privacy_filters(browser: &Browser) {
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

#[cfg(test)]
mod tests {
    use super::site_key;

    #[test]
    fn site_keys_keep_the_existing_lowercase_host_boundary() {
        assert_eq!(
            site_key("https://Example.org/path"),
            Some("example.org".into())
        );
    }
}
