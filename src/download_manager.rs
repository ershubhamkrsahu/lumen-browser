use super::*;

#[derive(Clone)]
pub(super) struct DownloadRecord {
    pub(super) id: u64,
    pub(super) name: String,
    pub(super) source: String,
    pub(super) destination: Option<PathBuf>,
    pub(super) received: u64,
    pub(super) total: Option<u64>,
    pub(super) status: String,
    pub(super) error: Option<String>,
}

pub(super) fn download_filename(suggested: &str) -> String {
    PathBuf::from(suggested)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty() && *name != "." && *name != "..")
        .unwrap_or("download")
        .to_string()
}

fn downloads_directory() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let explicit = std::env::var_os("XDG_DOWNLOAD_DIR").map(PathBuf::from);
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    let config_text = std::fs::read_to_string(config.join("user-dirs.dirs")).ok();
    resolve_download_dir(&home, explicit.as_deref(), config_text.as_deref())
}

pub(super) fn preference_downloads_directory(browser: &Browser) -> PathBuf {
    if !browser.preferences.downloads_directory.is_empty() {
        return PathBuf::from(&browser.preferences.downloads_directory);
    }
    downloads_directory()
}

pub(super) fn choose_download_destination(
    browser: &Rc<RefCell<Browser>>,
    suggested_name: &str,
    directory: &std::path::Path,
) -> Option<PathBuf> {
    let parent = browser.borrow().gtk_window.clone();
    let dialog = gtk::FileChooserDialog::with_buttons(
        Some("Save download"),
        parent.as_ref(),
        gtk::FileChooserAction::Save,
        &[
            ("Cancel", gtk::ResponseType::Cancel),
            ("Save", gtk::ResponseType::Accept),
        ],
    );
    dialog.set_current_folder(directory);
    dialog.set_current_name(&download_filename(suggested_name));
    let path = if dialog.run() == gtk::ResponseType::Accept {
        dialog.filename()
    } else {
        None
    };
    dialog.close();
    path
}

fn resolve_download_dir(
    home: &std::path::Path,
    explicit: Option<&std::path::Path>,
    config: Option<&str>,
) -> PathBuf {
    if let Some(path) = explicit.filter(|path| path.is_absolute()) {
        return path.to_path_buf();
    }
    if let Some(value) = config.and_then(|contents| {
        contents.lines().find_map(|line| {
            line.strip_prefix("XDG_DOWNLOAD_DIR=")
                .map(|value| value.trim().trim_matches('"').trim_matches('\''))
        })
    }) {
        let value = value.replace("$HOME", &home.to_string_lossy());
        let path = value
            .strip_prefix("~/")
            .map(|tail| home.join(tail))
            .unwrap_or_else(|| PathBuf::from(value));
        if path.is_absolute() {
            return path;
        }
    }
    home.join("Downloads")
}

pub(super) fn unique_download_path_in(base: &std::path::Path, filename: &str) -> PathBuf {
    let _ = std::fs::create_dir_all(base);
    let name = download_filename(filename);
    let path = PathBuf::from(&name);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let extension = path.extension().and_then(|s| s.to_str());
    for suffix in 0..10000 {
        let candidate_name = if suffix == 0 {
            name.clone()
        } else if let Some(extension) = extension {
            format!("{stem} ({suffix}).{extension}")
        } else {
            format!("{stem} ({suffix})")
        };
        let candidate = base.join(candidate_name);
        if !candidate.exists() {
            return candidate;
        }
    }
    base.join(format!("{}-{}", std::process::id(), name))
}

pub(super) fn assign_download_destination(
    browser: &Rc<RefCell<Browser>>,
    source: &str,
    destination: PathBuf,
) {
    if std::env::var_os("LUMEN_TRACE_DOWNLOADS").is_some() {
        eprintln!(
            "DOWNLOAD_DESTINATION source={source} path={}",
            destination.display()
        );
    }
    if let Some(record) = browser
        .borrow_mut()
        .downloads
        .iter_mut()
        .find(|record| record.source == source && record.destination.is_none())
    {
        record.name = destination
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Download")
            .to_string();
        record.destination = Some(destination);
    }
    notify_shell(browser);
    refresh_downloads_window(browser);
}

#[cfg(test)]
mod download_tests {
    use super::*;

    #[test]
    fn download_destinations_keep_existing_files_and_strip_directories() {
        let root = std::env::temp_dir().join(format!("lumen-download-test-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let existing = root.join("report.txt");
        std::fs::write(&existing, b"existing data").unwrap();
        let next = unique_download_path_in(&root, "../../report.txt");
        assert_eq!(next.file_name().unwrap(), "report (1).txt");
        assert_eq!(std::fs::read(existing).unwrap(), b"existing data");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn downloads_default_to_profile_home_not_current_directory() {
        let home = PathBuf::from("/tmp/lumen-disposable-profile");
        assert_eq!(
            resolve_download_dir(&home, None, None),
            home.join("Downloads")
        );
        assert_eq!(
            resolve_download_dir(&home, None, Some("XDG_DOWNLOAD_DIR=\"$HOME/Files\"")),
            home.join("Files")
        );
        assert_eq!(
            resolve_download_dir(
                &home,
                Some(std::path::Path::new("/tmp/custom-downloads")),
                None
            ),
            PathBuf::from("/tmp/custom-downloads")
        );
    }
}

pub(super) fn track_download(browser: &Rc<RefCell<Browser>>, download: &webkit2gtk::Download) {
    download.set_allow_overwrite(false);
    let id = {
        let mut app = browser.borrow_mut();
        let id = app.next_download_id;
        app.next_download_id += 1;
        let source = download
            .request()
            .and_then(|request| request.uri())
            .map(|uri| uri.to_string())
            .unwrap_or_default();
        let name = download
            .response()
            .and_then(|response| response.suggested_filename())
            .map(|name| download_filename(&name))
            .unwrap_or_else(|| "Download".into());
        app.downloads.push(DownloadRecord {
            id,
            name,
            source,
            destination: None,
            received: 0,
            total: None,
            status: "downloading".into(),
            error: None,
        });
        app.download_handles.insert(id, download.clone());
        id
    };

    let app = Rc::clone(browser);
    download.connect_response_notify(move |download| {
        if let Some(response) = download.response() {
            if let Some(record) = app
                .borrow_mut()
                .downloads
                .iter_mut()
                .find(|record| record.id == id)
            {
                let total = response.content_length();
                record.total = (total > 0).then_some(total);
                if record.name == "Download" {
                    record.name = response
                        .suggested_filename()
                        .map(|name| download_filename(&name))
                        .unwrap_or_else(|| "Download".into());
                }
            }
            notify_shell(&app);
            refresh_downloads_window(&app);
        }
    });
    let app = Rc::clone(browser);
    download.connect_received_data(move |download, _| {
        let received = download.received_data_length();
        let total = download
            .response()
            .map(|response| response.content_length())
            .filter(|n| *n > 0);
        if let Some(record) = app
            .borrow_mut()
            .downloads
            .iter_mut()
            .find(|item| item.id == id)
        {
            record.received = received;
            record.total = total;
        }
        notify_shell(&app);
        refresh_downloads_window(&app);
    });
    let app = Rc::clone(browser);
    download.connect_failed(move |_, error| {
        if let Some(record) = app
            .borrow_mut()
            .downloads
            .iter_mut()
            .find(|item| item.id == id)
        {
            if record.status != "cancelled" {
                record.status = "failed".into();
                record.error = Some(error.to_string());
            }
        }
        app.borrow_mut().download_handles.remove(&id);
        notify_shell(&app);
        refresh_downloads_window(&app);
    });
    let app = Rc::clone(browser);
    download.connect_finished(move |download| {
        let received = download.received_data_length();
        let total = download
            .response()
            .map(|response| response.content_length())
            .filter(|total| *total > 0);
        let completion_error = incomplete_download_error(received, total);
        let partial_file = {
            let mut app = app.borrow_mut();
            app.downloads
                .iter_mut()
                .find(|item| item.id == id)
                .and_then(|record| {
                    if record.status != "downloading" {
                        return None;
                    }
                    record.received = received;
                    record.total = total;
                    if let Some(error) = completion_error {
                        record.status = "failed".into();
                        record.error = Some(error);
                        record.destination.clone()
                    } else {
                        record.status = "complete".into();
                        record.error = None;
                        None
                    }
                })
        };
        if let Some(path) = partial_file {
            let _ = std::fs::remove_file(path);
        }
        app.borrow_mut().download_handles.remove(&id);
        notify_shell(&app);
        refresh_downloads_window(&app);
    });
    notify_shell(browser);
    refresh_downloads_window(browser);
}

fn refresh_downloads_window(browser: &Rc<RefCell<Browser>>) {
    let (list, records) = {
        let app = browser.borrow();
        if app.downloads_window.is_none() {
            return;
        }
        let Some(list) = app.downloads_list.clone() else {
            return;
        };
        (list, app.downloads.clone())
    };
    for child in list.children() {
        list.remove(&child);
    }
    if records.is_empty() {
        let empty = gtk::Label::new(Some("No downloads yet"));
        empty.set_margin_top(20);
        empty.set_margin_bottom(20);
        list.pack_start(&empty, false, false, 0);
    }
    for record in records {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let details = gtk::Box::new(gtk::Orientation::Vertical, 3);
        details.set_hexpand(true);
        let title = gtk::Label::new(Some(&record.name));
        title.set_xalign(0.0);
        let status_text = match record.status.as_str() {
            "downloading" => match record.total {
                Some(total) => format!(
                    "{} / {}",
                    format_bytes(record.received),
                    format_bytes(total)
                ),
                None => format!("{} received · size unknown", format_bytes(record.received)),
            },
            "complete" => record
                .destination
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "Complete".into()),
            "failed" => record
                .error
                .clone()
                .unwrap_or_else(|| "Download failed".into()),
            _ => "Cancelled".into(),
        };
        let subtitle = gtk::Label::new(Some(&status_text));
        subtitle.set_xalign(0.0);
        subtitle.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        details.pack_start(&title, false, false, 0);
        details.pack_start(&subtitle, false, false, 0);
        row.pack_start(&details, true, true, 0);
        if record.status == "downloading" {
            let progress = gtk::ProgressBar::new();
            if let Some(total) = record.total.filter(|total| *total > 0) {
                progress.set_fraction((record.received as f64 / total as f64).clamp(0.0, 1.0));
            } else {
                progress.pulse();
            }
            progress.set_size_request(100, -1);
            row.pack_start(&progress, false, false, 0);
            let cancel = gtk::Button::with_label("Cancel");
            let app = Rc::downgrade(browser);
            cancel.connect_clicked(move |_| {
                if let Some(app) = app.upgrade() {
                    cancel_download(&app, record.id);
                }
            });
            row.pack_start(&cancel, false, false, 0);
        } else {
            let action = gtk::Button::with_label(if record.status == "failed" {
                "Retry"
            } else if record.status == "complete" {
                "Open"
            } else {
                "Dismiss"
            });
            let app = Rc::downgrade(browser);
            let id = record.id;
            let status = record.status.clone();
            action.connect_clicked(move |_| {
                if let Some(app) = app.upgrade() {
                    if status == "failed" {
                        retry_download(&app, id);
                    } else if status == "complete" {
                        open_download(&app, id);
                    } else {
                        dismiss_download(&app, id);
                    }
                }
            });
            row.pack_start(&action, false, false, 0);
        }
        if record.status == "complete" {
            let folder = gtk::Button::with_label("Show in Folder");
            let app = Rc::downgrade(browser);
            let id = record.id;
            folder.connect_clicked(move |_| {
                if let Some(app) = app.upgrade() {
                    show_download_folder(&app, id);
                }
            });
            row.pack_start(&folder, false, false, 0);
        }
        list.pack_start(&row, false, false, 6);
    }
    list.show_all();
}

pub(super) fn format_bytes(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

pub(super) fn show_downloads(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "downloads".into();
    open_page_panel(browser);
}

#[allow(dead_code)]
fn show_downloads_window(browser: &Rc<RefCell<Browser>>) {
    let mut app = browser.borrow_mut();
    if app.downloads_window.is_none() {
        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        window.set_title("Downloads — Lumen Browser");
        window.set_default_size(620, 420);
        let list = gtk::Box::new(gtk::Orientation::Vertical, 8);
        list.set_border_width(14);
        let scroll = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
        scroll.add(&list);
        window.add(&scroll);
        let weak = Rc::downgrade(browser);
        window.connect_delete_event(move |_, _| {
            if let Some(app) = weak.upgrade() {
                let mut app = app.borrow_mut();
                app.downloads_window = None;
                app.downloads_list = None;
            }
            glib::Propagation::Proceed
        });
        app.downloads_window = Some(window);
        app.downloads_list = Some(list);
    }
    let window = app.downloads_window.clone().unwrap();
    drop(app);
    refresh_downloads_window(browser);
    window.show_all();
    window.present();
}

pub(super) fn cancel_download(browser: &Rc<RefCell<Browser>>, id: u64) {
    let handle = {
        let mut app = browser.borrow_mut();
        if let Some(record) = app.downloads.iter_mut().find(|record| record.id == id) {
            record.status = "cancelled".into();
            record.error = None;
        }
        app.download_handles.get(&id).cloned()
    };
    if let Some(handle) = handle {
        handle.cancel();
    }
    notify_shell(browser);
    refresh_downloads_window(browser);
}

pub(super) fn retry_download(browser: &Rc<RefCell<Browser>>, id: u64) {
    let (source, context) = {
        let app = browser.borrow();
        let source = app
            .downloads
            .iter()
            .find(|record| record.id == id)
            .map(|record| record.source.clone());
        let context = app
            .active_id
            .and_then(|active| app.tabs.iter().find(|tab| tab.id == active))
            .and_then(|tab| tab.view.as_ref())
            .and_then(|view| view.webview().context());
        (source, context)
    };
    if let (Some(source), Some(context)) = (source, context) {
        if source.starts_with("https://") || source.starts_with("http://") {
            let _ = context.download_uri(&source);
        }
    }
}

pub(super) fn open_download(browser: &Rc<RefCell<Browser>>, id: u64) {
    let path = browser
        .borrow()
        .downloads
        .iter()
        .find(|record| record.id == id)
        .filter(|record| record.status == "complete")
        .and_then(|record| record.destination.clone());
    if let Some(path) = path {
        let uri = gtk::gio::File::for_path(path).uri();
        if let Err(error) =
            gtk::show_uri_on_window(None::<&gtk::Window>, &uri, gtk::current_event_time())
        {
            eprintln!("DOWNLOAD_OPEN_FAILED {error}");
        }
    }
}

pub(super) fn show_download_folder(browser: &Rc<RefCell<Browser>>, id: u64) {
    let parent = browser
        .borrow()
        .downloads
        .iter()
        .find(|record| record.id == id)
        .and_then(|record| record.destination.as_ref())
        .and_then(|path| path.parent())
        .map(PathBuf::from);
    if let Some(parent) = parent {
        let uri = gtk::gio::File::for_path(parent).uri();
        if let Err(error) =
            gtk::show_uri_on_window(None::<&gtk::Window>, &uri, gtk::current_event_time())
        {
            eprintln!("DOWNLOAD_FOLDER_FAILED {error}");
        }
    }
}

pub(super) fn open_downloads_folder(browser: &Rc<RefCell<Browser>>) {
    let path = preference_downloads_directory(&browser.borrow());
    let _ = std::fs::create_dir_all(&path);
    let uri = gtk::gio::File::for_path(path).uri();
    if let Err(error) =
        gtk::show_uri_on_window(None::<&gtk::Window>, &uri, gtk::current_event_time())
    {
        eprintln!("DOWNLOAD_FOLDER_FAILED {error}");
    }
}

pub(super) fn choose_download_folder(browser: &Rc<RefCell<Browser>>) {
    let parent = browser.borrow().gtk_window.clone();
    let dialog = gtk::FileChooserDialog::with_buttons(
        Some("Choose download folder"),
        parent.as_ref(),
        gtk::FileChooserAction::SelectFolder,
        &[
            ("Cancel", gtk::ResponseType::Cancel),
            ("Choose", gtk::ResponseType::Accept),
        ],
    );
    if dialog.run() == gtk::ResponseType::Accept {
        if let Some(path) = dialog.filename().filter(|path| path.is_dir()) {
            let mut app = browser.borrow_mut();
            app.preferences.downloads_directory = path.to_string_lossy().into_owned();
            persist_session(&app);
        }
    }
    dialog.close();
    notify_shell(browser);
}

pub(super) fn dismiss_download(browser: &Rc<RefCell<Browser>>, id: u64) {
    let mut app = browser.borrow_mut();
    if app.download_handles.contains_key(&id) {
        return;
    }
    app.downloads.retain(|record| record.id != id);
    drop(app);
    notify_shell(browser);
    refresh_downloads_window(browser);
}
