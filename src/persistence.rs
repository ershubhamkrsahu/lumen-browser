use super::*;

pub(super) fn persist_session(browser: &Browser) {
    let path = data_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let data = PersistentData {
        session: browser.session.clone(),
        bookmarks: browser.bookmarks.clone(),
        history: browser.history.clone(),
        search_provider: browser.search_provider.clone(),
        preferences: browser.preferences.clone(),
        recently_closed: browser.closed_tabs.clone(),
        named_sessions: browser.named_sessions.clone(),
        site_permissions: browser.site_permissions.clone(),
    };
    let _ = save_data_atomic(&path, &data);
}

pub(super) fn data_path() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"))
                .join(".local/state/lumen-browser")
        })
        .join("lumen-browser-state.json")
}

pub(super) fn load_data() -> Option<PersistentData> {
    let input = std::fs::read_to_string(data_path()).ok()?;
    lumen_browser::decode_data(&input).ok()
}
