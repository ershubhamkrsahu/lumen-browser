use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TabState {
    pub title: String,
    pub url: String,
    pub scroll_y: u32,
    pub form_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SessionState {
    pub active: usize,
    pub tabs: Vec<TabState>,
}

impl SessionState {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            active: 0,
            tabs: vec![TabState {
                title: "New tab".into(),
                url: url.into(),
                scroll_y: 0,
                form_state: String::new(),
            }],
        }
    }

    pub fn add_tab(&mut self, url: impl Into<String>) -> usize {
        self.tabs.push(TabState {
            title: "New tab".into(),
            url: url.into(),
            scroll_y: 0,
            form_state: String::new(),
        });
        self.active = self.tabs.len() - 1;
        self.active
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
    serde_json::from_str(input)
}
