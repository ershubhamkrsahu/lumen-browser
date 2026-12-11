use lumen_browser::{
    choose_lru_victim, decode_data, decode_session, encode_session, save_data_atomic, Bookmark,
    ClosedTabEntry, DiscardEligibility, PersistentData, SessionState, TabResidency, TabState,
};

#[test]
fn address_bar_distinguishes_urls_domains_searches_and_unsupported_schemes() {
    assert_eq!(
        lumen_browser::normalize_address("lumen://settings/", "https://search/?q={query}").unwrap(),
        lumen_browser::SETTINGS_PAGE_URL
    );
    assert_eq!(
        lumen_browser::normalize_address("https://docs.rs", "https://search/?q={query}").unwrap(),
        "https://docs.rs"
    );
    assert_eq!(
        lumen_browser::normalize_address("docs.rs", "https://search/?q={query}").unwrap(),
        "https://docs.rs"
    );
    assert_eq!(
        lumen_browser::normalize_address("Rust ownership", "https://search/?q={query}").unwrap(),
        "https://search/?q=Rust+ownership"
    );
    assert!(
        lumen_browser::normalize_address("javascript:alert(1)", "https://search/?q={query}")
            .is_err()
    );
}

#[test]
fn profile_data_round_trip_preserves_bookmarks_and_history() {
    let mut data = PersistentData::from_session(SessionState::new("https://example.com"));
    data.preferences.default_zoom = 1.25;
    data.preferences.site_zoom.insert("example.com".into(), 1.5);
    data.bookmarks.push(Bookmark {
        title: "Example".into(),
        url: "https://example.com".into(),
        added_at: 1,
    });
    data.history.push(lumen_browser::HistoryEntry {
        title: "Example".into(),
        url: "https://example.com".into(),
        visited_at: 1,
    });
    data.recently_closed.push(ClosedTabEntry {
        title: "Research notes".into(),
        url: "https://example.com/notes".into(),
        pinned: true,
        group: Some("Research".into()),
    });
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.json");
    save_data_atomic(&path, &data).unwrap();
    assert_eq!(
        decode_data(&std::fs::read_to_string(path).unwrap()).unwrap(),
        data
    );
}

#[test]
fn old_profile_data_defaults_recently_closed_and_closed_entries_omit_page_state() {
    let old = r#"{"session":{"active":0,"tabs":[{"id":1,"title":"A","url":"https://example.com","scroll_y":0,"form_state":"","residency":"Live","last_used":0}],"next_id":2},"bookmarks":[],"history":[]}"#;
    let mut data = decode_data(old).unwrap();
    assert!(data.recently_closed.is_empty());
    data.recently_closed.push(ClosedTabEntry {
        title: "A".into(),
        url: "https://example.com".into(),
        pinned: false,
        group: None,
    });
    let encoded = serde_json::to_value(data).unwrap();
    let closed = &encoded["recently_closed"][0];
    assert!(closed.get("form_state").is_none());
    assert!(closed.get("scroll_y").is_none());
}

#[test]
fn tabs_close_without_losing_the_last_tab() {
    let mut s = SessionState::new("lumen://fixture");
    s.add_tab("lumen://second");
    s.close_tab(0);
    assert_eq!(s.tabs.len(), 1);
    s.close_tab(0);
    assert_eq!(s.tabs.len(), 1);
}

#[test]
fn session_round_trip_preserves_unsaved_state() {
    let mut s = SessionState::new("lumen://fixture");
    s.tabs[0].scroll_y = 480;
    s.tabs[0].form_state = "unsaved".into();
    s.tabs[0].pinned = true;
    s.tabs[0].group = Some("Research".into());
    let restored = decode_session(&encode_session(&s).unwrap()).unwrap();
    assert_eq!(restored, s);
}

#[test]
fn older_sessions_default_tab_organization_metadata() {
    let old = r#"{"active":0,"next_id":2,"tabs":[{"id":1,"title":"A","url":"https://example.com","scroll_y":0,"form_state":"","residency":"Live","last_used":0}]}"#;
    let restored = decode_session(old).unwrap();
    assert!(!restored.tabs[0].pinned);
    assert_eq!(restored.tabs[0].group, None);
}

#[test]
fn tab_group_names_are_trimmed_and_bounded() {
    assert_eq!(
        lumen_browser::normalize_tab_group(Some("  Reading  ".into())).unwrap(),
        Some("Reading".into())
    );
    assert_eq!(
        lumen_browser::normalize_tab_group(Some("  ".into())).unwrap(),
        None
    );
    assert!(lumen_browser::normalize_tab_group(Some("x".repeat(33))).is_err());
    assert!(lumen_browser::normalize_tab_group(Some("bad\nname".into())).is_err());
}

#[test]
fn assigning_a_group_unpins_tab_and_clearing_removes_group() {
    let mut tab = SessionState::new("https://example.com").tabs.remove(0);
    tab.pinned = true;
    lumen_browser::assign_tab_group(&mut tab, Some("Reading".into())).unwrap();
    assert!(!tab.pinned);
    assert_eq!(tab.group.as_deref(), Some("Reading"));
    lumen_browser::assign_tab_group(&mut tab, None).unwrap();
    assert_eq!(tab.group, None);
}

#[test]
fn short_known_length_downloads_are_failures_but_unknown_lengths_are_not() {
    assert_eq!(
        lumen_browser::incomplete_download_error(23, Some(4_194_304)).as_deref(),
        Some("Incomplete download: received 23 of 4194304 bytes")
    );
    assert_eq!(
        lumen_browser::incomplete_download_error(4_194_304, Some(4_194_304)),
        None
    );
    assert_eq!(lumen_browser::incomplete_download_error(23, None), None);
}

#[test]
fn stable_ids_survive_close_and_new_tab() {
    let mut session = SessionState::new("lumen://one");
    let second = session.add_tab("lumen://two");
    let second_id = session.tabs[second].id;
    session.close_tab(0);
    session.add_tab("lumen://three");
    assert_eq!(session.tabs[0].id, second_id);
    assert_ne!(session.tabs[1].id, second_id);
}

#[test]
fn discard_protects_active_and_unsaved_work() {
    assert!(!DiscardEligibility {
        active: true,
        unsaved_input: false,
        active_work: false,
        private_session: false
    }
    .allowed());
    assert!(!DiscardEligibility {
        active: false,
        unsaved_input: true,
        active_work: false,
        private_session: false
    }
    .allowed());
    assert!(DiscardEligibility {
        active: false,
        unsaved_input: false,
        active_work: false,
        private_session: false
    }
    .allowed());
}

#[test]
fn lru_policy_keeps_active_and_dirty_tabs() {
    let tabs = vec![
        TabState {
            id: 1,
            title: "A".into(),
            url: "a".into(),
            scroll_y: 0,
            form_state: String::new(),
            residency: TabResidency::Live,
            last_used: 30,
            pinned: false,
            group: None,
        },
        TabState {
            id: 2,
            title: "B".into(),
            url: "b".into(),
            scroll_y: 0,
            form_state: String::new(),
            residency: TabResidency::Live,
            last_used: 10,
            pinned: false,
            group: None,
        },
        TabState {
            id: 3,
            title: "C".into(),
            url: "c".into(),
            scroll_y: 0,
            form_state: "dirty".into(),
            residency: TabResidency::Live,
            last_used: 1,
            pinned: false,
            group: None,
        },
        TabState {
            id: 4,
            title: "D".into(),
            url: "d".into(),
            scroll_y: 0,
            form_state: String::new(),
            residency: TabResidency::Live,
            last_used: 20,
            pinned: false,
            group: None,
        },
    ];
    assert_eq!(choose_lru_victim(&tabs, 1, 1), Some(2));
    assert_eq!(choose_lru_victim(&tabs, 1, 3), None);
}

#[test]
fn lru_policy_does_not_evict_when_switching_within_cap() {
    let mut tabs = SessionState::new("a").tabs;
    tabs.push(TabState {
        id: 2,
        title: "B".into(),
        url: "b".into(),
        scroll_y: 0,
        form_state: String::new(),
        residency: TabResidency::Live,
        last_used: 1,
        pinned: false,
        group: None,
    });
    assert_eq!(choose_lru_victim(&tabs, 1, 1), None);
}
