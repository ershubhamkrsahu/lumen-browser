use lumen_browser::{decode_session, encode_session, SessionState};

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
    let restored = decode_session(&encode_session(&s).unwrap()).unwrap();
    assert_eq!(restored, s);
}
