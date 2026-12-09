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
        id: u64,
    },
    ActivateTab {
        id: u64,
    },
    Reload {
        id: u64,
    },
    Back {
        id: u64,
    },
    Forward {
        id: u64,
    },
    Stop {
        id: u64,
    },
    ToggleDevTools,
    OpenSettings,
    CloseSettings,
    SetPreference {
        key: String,
        value: serde_json::Value,
    },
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
}
