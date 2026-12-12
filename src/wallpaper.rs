use super::*;

pub(super) fn ui_asset_root() -> PathBuf {
    let installed = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(PathBuf::from))
        .map(|bin| bin.join("../share/lumen-browser/ui"));
    installed
        .filter(|path| path.join("index.html").is_file())
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui/dist"))
}

pub(super) fn safe_wallpaper_filename(name: &str) -> Option<&str> {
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

pub(super) fn is_valid_wallpaper_value(value: &str) -> bool {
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

pub(super) fn image_mime_for_path(relative: &str) -> &'static str {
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

pub(super) fn custom_wallpapers_dir() -> PathBuf {
    data_path()
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("wallpapers")
}

pub(super) fn list_custom_wallpapers() -> Vec<String> {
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

pub(super) fn reload_home_tabs(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn choose_custom_wallpaper(browser: &Rc<RefCell<Browser>>) {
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

pub(super) fn remove_custom_wallpaper(browser: &Rc<RefCell<Browser>>, name: &str) {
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
