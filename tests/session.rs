use lumen_browser::{decode_session, encode_session, DiscardEligibility, SessionState};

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
