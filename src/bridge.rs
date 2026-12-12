use crate::Bookmark;
use serde::Deserialize;

/// Commands accepted from the trusted React shell. Page content is never
/// allowed to enter this parser: callers must check the `lumen-shell:` origin.
#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum BrowserCommand {
    Navigate {
        url: String,
    },
    CreateTab {
        url: Option<String>,
    },
    CloseTab {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    TogglePinned {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    SetTabGroup {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
        name: Option<String>,
    },
    ActivateTab {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    Reload {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    Back {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    Forward {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    Stop {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    ToggleDevTools,
    OpenSettings,
    OpenMenu,
    CloseSettings,
    OpenDownloads,
    OpenDownloadsFolder,
    ChooseDownloadFolder,
    OpenPrivacy,
    OpenHistory,
    OpenBookmarks,
    RestoreClosedTab,
    SetSitePermission {
        site: String,
        permission: String,
        allowed: bool,
    },
    SaveNamedSession {
        name: String,
    },
    RestoreNamedSession {
        name: String,
    },
    DeleteNamedSession {
        name: String,
    },
    ClearHistory,
    ClearBrowsingData {
        range: String,
    },
    RemoveBookmark {
        url: String,
    },
    ImportBookmarks {
        items: Vec<Bookmark>,
    },
    SetProtectionEnabled {
        enabled: bool,
    },
    SetSiteProtectionException {
        site: String,
        enabled: bool,
    },
    OpenSiteData,
    CancelDownload {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    RetryDownload {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    DismissDownload {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    OpenDownloadedFile {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    ShowDownloadFolder {
        #[serde(deserialize_with = "tab_id")]
        id: u64,
    },
    FocusPage,
    SetChromeFocus {
        focused: bool,
    },
    SetChromeHover {
        area: String,
        hovered: bool,
    },
    WindowClose,
    WindowMinimize,
    WindowMaximize,
    WindowDrag,
    PointerTrace {
        stage: String,
        detail: String,
    },
    SetPreference {
        key: String,
        value: serde_json::Value,
    },
    ChooseWallpaper,
    RemoveCustomWallpaper {
        name: String,
    },
}

fn tab_id<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    value
        .as_u64()
        .or_else(|| value.as_str()?.parse().ok())
        .ok_or_else(|| serde::de::Error::custom("invalid tab ID"))
}

pub fn parse_trusted(body: &str, scheme: Option<&str>) -> Option<BrowserCommand> {
    if scheme != Some("lumen-shell") {
        return None;
    }
    let envelope = serde_json::from_str::<serde_json::Value>(body).ok()?;
    if envelope.get("kind")?.as_str()? != "browser-command" {
        return None;
    }
    serde_json::from_value(envelope.get("command")?.clone()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_react_string_ids_and_rejects_invalid_ids() {
        for action in [
            "activateTab",
            "closeTab",
            "reload",
            "back",
            "forward",
            "stop",
        ] {
            let body = format!(
                r#"{{"kind":"browser-command","command":{{"type":"{action}","id":"42"}}}}"#
            );
            assert!(parse_trusted(&body, Some("lumen-shell")).is_some());
            assert!(parse_trusted(&body.replace("42", "invalid"), Some("lumen-shell")).is_none());
        }
    }

    #[test]
    fn rejects_page_origins() {
        let body = r#"{"kind":"browser-command","command":{"type":"createTab"}}"#;
        assert!(parse_trusted(body, Some("file")).is_none());
        assert!(parse_trusted(body, Some("https")).is_none());
    }

    #[test]
    fn accepts_only_typed_shell_commands() {
        let body = r#"{"kind":"browser-command","command":{"type":"createTab","url":"https://example.com"}}"#;
        assert!(matches!(
            parse_trusted(body, Some("lumen-shell")),
            Some(BrowserCommand::CreateTab { .. })
        ));
        assert!(parse_trusted("not-json", Some("lumen-shell")).is_none());
    }

    #[test]
    fn accepts_window_control_commands() {
        for action in [
            "windowClose",
            "windowMinimize",
            "windowMaximize",
            "windowDrag",
        ] {
            let body = format!(r#"{{"kind":"browser-command","command":{{"type":"{action}"}}}}"#);
            assert!(parse_trusted(&body, Some("lumen-shell")).is_some());
        }
    }

    #[test]
    fn accepts_wallpaper_commands() {
        let choose = r#"{"kind":"browser-command","command":{"type":"chooseWallpaper"}}"#;
        assert!(matches!(
            parse_trusted(choose, Some("lumen-shell")),
            Some(BrowserCommand::ChooseWallpaper)
        ));
        let remove = r#"{"kind":"browser-command","command":{"type":"removeCustomWallpaper","name":"custom-1.jpg"}}"#;
        assert!(matches!(
            parse_trusted(remove, Some("lumen-shell")),
            Some(BrowserCommand::RemoveCustomWallpaper { .. })
        ));
    }
}
