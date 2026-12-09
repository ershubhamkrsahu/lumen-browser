use lumen_browser::{decode_session, encode_session, SessionState};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

const SHELL: &str = include_str!("../fixtures/shell.html");

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Lumen Browser")
        .build(&event_loop)
        .unwrap();
    let session = Arc::new(Mutex::new(SessionState::new("lumen://fixture")));
    let session_for_ipc = Arc::clone(&session);
    let builder = WebViewBuilder::new()
        .with_html(SHELL)
        .with_initialization_script("window.LUMEN_CONTROLLED_FIXTURE = true;")
        .with_ipc_handler(move |request| {
            let mut session = session_for_ipc.lock().expect("session lock");
            match request.body().as_str() {
                "new-tab" => {
                    session.add_tab("lumen://fixture");
                }
                body if body.starts_with("close:") => {
                    if let Ok(i) = body[6..].parse() {
                        session.close_tab(i);
                    }
                }
                body if body.starts_with("save:") => {
                    let _ = std::fs::write(session_path(), &body[5..]);
                }
                "restore" => {
                    if let Ok(saved) = std::fs::read_to_string(session_path()) {
                        if let Ok(restored) = decode_session(&saved) {
                            *session = restored;
                        }
                    }
                }
                _ => {}
            }
            let payload = encode_session(&session).unwrap_or_else(|_| "{}".into());
            let _ = payload;
        });
    #[cfg(target_os = "linux")]
    let _webview = builder.build_gtk(
        window
            .default_vbox()
            .expect("Tao did not create its default GTK container"),
    )?;
    #[cfg(not(target_os = "linux"))]
    let _webview = builder.build(&window)?;
    event_loop.run(move |event, _, control_flow| {
        *control_flow =
            ControlFlow::WaitUntil(std::time::Instant::now() + Duration::from_millis(50));
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}

fn session_path() -> std::path::PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp"))
        .join("lumen-browser-session.json")
}
