use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClosedTabEntry {
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub group: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NamedSession {
    pub name: String,
    pub tabs: Vec<ClosedTabEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SitePermission {
    pub site: String,
    pub permission: String,
    pub allowed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TabState {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub scroll_y: u32,
    pub form_state: String,
    #[serde(default)]
    pub residency: TabResidency,
    #[serde(default)]
    pub last_used: u64,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub group: Option<String>,
}

pub fn normalize_tab_group(name: Option<String>) -> Result<Option<String>, &'static str> {
    let group = name
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if group
        .as_ref()
        .is_some_and(|value| value.chars().count() > 32 || value.chars().any(char::is_control))
    {
        return Err("group name must contain at most 32 printable characters");
    }
    Ok(group)
}

pub fn assign_tab_group(tab: &mut TabState, name: Option<String>) -> Result<(), &'static str> {
    tab.group = normalize_tab_group(name)?;
    if tab.group.is_some() {
        tab.pinned = false;
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SessionState {
    pub active: usize,
    pub tabs: Vec<TabState>,
    #[serde(default)]
    pub next_id: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TabResidency {
    RestoredUnloaded,
    Live,
    Discarded,
}

impl Default for TabResidency {
    fn default() -> Self {
        Self::Live
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscardEligibility {
    pub active: bool,
    pub unsaved_input: bool,
    pub active_work: bool,
    pub private_session: bool,
}

impl DiscardEligibility {
    pub fn allowed(self) -> bool {
        !self.active && !self.unsaved_input && !self.active_work && !self.private_session
    }
}

/// Select the least-recently-used live background tab once the inactive-view
/// cap is exceeded. Unknown or dirty tabs are deliberately not candidates.
pub fn choose_lru_victim(
    tabs: &[TabState],
    active_id: u64,
    max_live_inactive: usize,
) -> Option<u64> {
    let live_inactive = tabs
        .iter()
        .filter(|tab| {
            tab.id != active_id && tab.residency == TabResidency::Live && tab.form_state.is_empty()
        })
        .count();
    if live_inactive <= max_live_inactive {
        return None;
    }
    tabs.iter()
        .filter(|tab| {
            tab.id != active_id && tab.residency == TabResidency::Live && tab.form_state.is_empty()
        })
        .min_by_key(|tab| tab.last_used)
        .map(|tab| tab.id)
}

impl SessionState {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            active: 0,
            next_id: 2,
            tabs: vec![TabState {
                id: 1,
                title: "New tab".into(),
                url: url.into(),
                scroll_y: 0,
                form_state: String::new(),
                residency: TabResidency::Live,
                last_used: 0,
                pinned: false,
                group: None,
            }],
        }
    }

    pub fn add_tab(&mut self, url: impl Into<String>) -> usize {
        let id = if self.next_id == 0 { 1 } else { self.next_id };
        self.next_id = id.saturating_add(1);
        self.tabs.push(TabState {
            id,
            title: "New tab".into(),
            url: url.into(),
            scroll_y: 0,
            form_state: String::new(),
            residency: TabResidency::Live,
            last_used: 0,
            pinned: false,
            group: None,
        });
        self.active = self.tabs.len() - 1;
        self.active
    }

    pub fn normalize_ids(&mut self) {
        let mut next = self.next_id.max(1);
        for (index, tab) in self.tabs.iter_mut().enumerate() {
            if tab.id == 0 {
                tab.id = index as u64 + 1;
            }
            next = next.max(tab.id.saturating_add(1));
        }
        self.next_id = next;
        self.active = self.active.min(self.tabs.len().saturating_sub(1));
    }

    pub fn close_tab(&mut self, index: usize) {
        if self.tabs.len() <= 1 || index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        self.active = self.active.min(self.tabs.len() - 1);
    }
}

pub fn encode_session(session: &SessionState) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(session)
}
pub fn decode_session(input: &str) -> Result<SessionState, serde_json::Error> {
    let mut session: SessionState = serde_json::from_str(input)?;
    session.normalize_ids();
    Ok(session)
}

pub fn save_session_atomic(path: &std::path::Path, session: &SessionState) -> std::io::Result<()> {
    let body = encode_session(session).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, body)?;
    std::fs::rename(tmp, path)
}
