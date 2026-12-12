pub const DEFAULT_SEARCH_PROVIDER: &str = "https://duckduckgo.com/?q={query}";
pub const HOME_PAGE_URL: &str = "lumen://home";
pub const SETTINGS_PAGE_URL: &str = "lumen://settings";

mod address;
mod downloads;
mod preferences;
mod profile;
mod session;

pub use address::normalize_address;
pub use downloads::incomplete_download_error;
pub use preferences::Preferences;
pub use profile::{
    decode_data, encode_data, save_data_atomic, Bookmark, HistoryEntry, PersistentData,
};
pub use session::{
    assign_tab_group, choose_lru_victim, decode_session, encode_session, normalize_tab_group,
    save_session_atomic, ClosedTabEntry, DiscardEligibility, NamedSession, SessionState,
    SitePermission, TabResidency, TabState,
};
