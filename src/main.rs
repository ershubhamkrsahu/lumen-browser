use gtk::prelude::*;
use lumen_browser::{choose_lru_victim, save_session_atomic, SessionState, TabResidency, TabState};
use std::{
    cell::RefCell,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
    time::Duration,
};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    platform::unix::WindowExtUnix,
    window::WindowBuilder,
};
use webkit2gtk::{PermissionRequestExt, WebContextExt, WebViewExt};
use wry::{NewWindowResponse, WebView, WebViewBuilder, WebViewBuilderExtUnix, WebViewExtUnix};

struct Tab {
    id: u64,
    state: TabState,
    view: Option<WebView>,
    tab_button: gtk::Button,
    tab_container: gtk::Box,
}
struct Browser {
    tabs: Vec<Tab>,
    session: SessionState,
    active_id: Option<u64>,
    next_id: u64,
    tab_bar: gtk::Box,
    content: gtk::Box,
    address: gtk::Entry,
    status: gtk::Label,
    auto_reclaim_limit: Option<usize>,
    usage_counter: u64,
    https_check_stage: u8,
}

fn main() -> wry::Result<()> {
    std::env::set_var("WEBKIT_FORCE_SANDBOX", "1");
    gtk::init().expect("initialize GTK before configuring WebKit");
    let event_loop = EventLoop::new();
    let window_size = std::env::var("LUMEN_WINDOW_SIZE")
        .ok()
        .and_then(|value| {
            let (width, height) = value.split_once('x')?;
            Some(tao::dpi::LogicalSize::new(
                width.parse::<f64>().ok()?,
                height.parse::<f64>().ok()?,
            ))
        })
        .unwrap_or_else(|| tao::dpi::LogicalSize::new(1100.0, 760.0));
    let window = WindowBuilder::new()
        .with_title("Lumen Browser")
        .with_inner_size(window_size)
        .build(&event_loop)
        .expect("create browser window");
    let root = window.default_vbox().expect("Tao GTK root container");
    let chrome = gtk::Box::new(gtk::Orientation::Vertical, 6);
    chrome.set_margin_top(8);
    chrome.set_margin_start(8);
    chrome.set_margin_end(8);
    chrome.set_margin_bottom(6);
    let navigation = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let back = gtk::Button::with_label("←");
    let forward = gtk::Button::with_label("→");
    let reload = gtk::Button::with_label("↻");
    let address = gtk::Entry::new();
    address.set_hexpand(true);
    address.set_text("Fixture A");
    let go = gtk::Button::with_label("Go");
    let new_tab = gtk::Button::with_label("＋");
    let discard = gtk::Button::with_label("Discard inactive");
    navigation.pack_start(&back, false, false, 0);
    navigation.pack_start(&forward, false, false, 0);
    navigation.pack_start(&reload, false, false, 0);
    navigation.pack_start(&address, true, true, 0);
    navigation.pack_start(&go, false, false, 0);
    navigation.pack_start(&new_tab, false, false, 0);
    navigation.pack_start(&discard, false, false, 0);
    let tab_bar = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let status = gtk::Label::new(Some("Ready: local fixtures only"));
    status.set_xalign(0.0);
    chrome.pack_start(&navigation, false, false, 0);
    chrome.pack_start(&tab_bar, false, false, 0);
    chrome.pack_start(&status, false, false, 0);
    root.pack_start(&chrome, false, false, 0);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.set_vexpand(true);
    content.set_hexpand(true);
    root.pack_start(&content, true, true, 0);
    let session = load_session().unwrap_or_else(|| SessionState::new(fixture_url("page-a.html")));
    let active_index = session.active.min(session.tabs.len().saturating_sub(1));
    let active_state = session.tabs.get(active_index).cloned();
    let mut session = session;
    if active_index < session.tabs.len() && active_index != 0 {
        let active = session.tabs.remove(active_index);
        session.tabs.insert(0, active);
        session.active = 0;
    }
    let active_id = active_state.as_ref().map(|state| state.id).unwrap_or(1);
    let active_url = active_state
        .map(|state| state.url)
        .unwrap_or_else(|| fixture_url("page-a.html"));
    let restored_background = session.tabs.iter().skip(1).cloned().collect::<Vec<_>>();
    let browser = Rc::new(RefCell::new(Browser {
        tabs: Vec::new(),
        session,
        active_id: None,
        next_id: active_id,
        tab_bar,
        content,
        address,
        status,
        auto_reclaim_limit: std::env::var("LUMEN_AUTO_RECLAIM_LIMIT")
            .ok()
            .and_then(|value| value.parse().ok()),
        usage_counter: 0,
        https_check_stage: 0,
    }));
    add_tab(&browser, active_url);
    for state in restored_background {
        add_metadata_tab(&browser, state);
    }
    wire_chrome(&browser, back, forward, reload, go, new_tab, discard);
    let address_for_shortcut = browser.borrow().address.clone();
    window
        .gtk_window()
        .connect_key_press_event(move |_, event| {
            let is_ctrl_l = event.state().contains(gtk::gdk::ModifierType::CONTROL_MASK)
                && event
                    .keyval()
                    .name()
                    .is_some_and(|name| name.eq_ignore_ascii_case("l"));
            if is_ctrl_l {
                address_for_shortcut.grab_focus();
                address_for_shortcut.select_region(0, -1);
                gtk::glib::Propagation::Stop
            } else {
                gtk::glib::Propagation::Proceed
            }
        });
    root.show_all();
    if std::env::var("LUMEN_ACCEPTANCE").as_deref() == Ok("live-state") {
        start_live_state_acceptance(Rc::clone(&browser));
    }
    if std::env::var("LUMEN_VIEWPORT_CHECK").is_ok() {
        start_viewport_check(Rc::clone(&browser));
        let app = Rc::clone(&browser);
        window.gtk_window().connect_size_allocate(move |_, _| {
            let app = Rc::clone(&app);
            gtk::glib::idle_add_local_once(move || report_active_viewport(&app, "resize"));
        });
    }
    if std::env::var("LUMEN_HTTPS_CHECK").as_deref() == Ok("1") {
        start_https_check(Rc::clone(&browser));
    }
    if let Ok(mode) = std::env::var("LUMEN_BENCHMARK") {
        start_ten_tab_benchmark(
            Rc::clone(&browser),
            mode == "ten-tabs-discard",
            mode == "ten-tabs-return" || mode == "ten-tabs-return-live",
            mode == "ten-tabs-return-live",
            mode == "ten-tabs-close-nine",
            if mode == "one-tab" { 1 } else { 10 },
        );
    }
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

fn start_https_check(browser: Rc<RefCell<Browser>>) {
    gtk::glib::timeout_add_local_once(Duration::from_millis(1200), move || {
        browser.borrow_mut().https_check_stage = 1;
        let target =
            std::env::var("LUMEN_HTTPS_URL").unwrap_or_else(|_| "https://example.com".to_string());
        browser.borrow().address.set_text(&target);
        navigate_from_address(&browser);
    });
}

fn start_viewport_check(browser: Rc<RefCell<Browser>>) {
    gtk::glib::timeout_add_local_once(Duration::from_millis(1500), move || {
        report_active_viewport(&browser, "launch");
    });
}

fn report_active_viewport(browser: &Rc<RefCell<Browser>>, reason: &'static str) {
    with_active(browser, |tab| {
        if let Some(view) = tab.view.as_ref() {
            let allocation = view.webview().allocation();
            let content_allocation = browser.borrow().content.allocation();
            let _ = view.evaluate_script_with_callback(
                "JSON.stringify({width:window.innerWidth,height:window.innerHeight})",
                move |result| {
                    eprintln!(
                        "VIEWPORT_CHECK reason={} content={}x{} webview={}x{} page={}",
                        reason,
                        content_allocation.width(),
                        content_allocation.height(),
                        allocation.width(),
                        allocation.height(),
                        result
                    );
                },
            );
        }
    });
}

fn start_ten_tab_benchmark(
    browser: Rc<RefCell<Browser>>,
    discard: bool,
    measure_return: bool,
    return_live: bool,
    close_nine: bool,
    workload_count: usize,
) {
    gtk::glib::timeout_add_local_once(Duration::from_millis(1000), move || {
        let fixtures = (1..=workload_count)
            .map(|index| format!("workload-{index:02}.html"))
            .collect::<Vec<_>>();
        let first_url = fixture_url(&fixtures[0]);
        with_active(&browser, |tab| {
            if let Some(view) = tab.view.as_ref() {
                let _ = view.load_url(&first_url);
            }
        });
        for fixture in fixtures.iter().skip(1) {
            add_tab(&browser, fixture_url(fixture));
        }
        let app = Rc::clone(&browser);
        gtk::glib::timeout_add_local_once(Duration::from_millis(5000), move || {
            verify_benchmark_workload(
                app,
                discard,
                measure_return,
                return_live,
                close_nine,
                workload_count,
            );
        });
    });
}

fn verify_benchmark_workload(
    browser: Rc<RefCell<Browser>>,
    discard: bool,
    measure_return: bool,
    return_live: bool,
    close_nine: bool,
    workload_count: usize,
) {
    let results = Arc::new(Mutex::new(Vec::<String>::new()));
    let expected = (1..=workload_count)
        .map(|index| format!("workload-{index:02}"))
        .collect::<Vec<_>>();
    {
        let app = browser.borrow();
        for (tab, expected_id) in app.tabs.iter().zip(expected.iter()) {
            if let Some(view) = tab.view.as_ref() {
                let results_for_callback = Arc::clone(&results);
                let script = format!(
                    "JSON.stringify({{id:window.lumenFixtureId,complete:window.lumenWorkloadComplete===true,expected:'{expected_id}',width:innerWidth,height:innerHeight,dpr:devicePixelRatio}})"
                );
                let _ = view.evaluate_script_with_callback(&script, move |value| {
                    let normalized = serde_json::from_str::<String>(&value).unwrap_or(value);
                    results_for_callback.lock().unwrap().push(normalized);
                });
            }
        }
    }
    let attempts = Rc::new(std::cell::Cell::new(0_u8));
    gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
        let done = results.lock().unwrap().clone();
        if done.len() < expected.len() {
            let next = attempts.get().saturating_add(1);
            attempts.set(next);
            if next > 20 {
                eprintln!(
                    "BENCHMARK_INCOMPLETE completed={}/{}",
                    done.len(),
                    workload_count
                );
                std::process::exit(2);
            }
            return gtk::glib::ControlFlow::Continue;
        }
        let all_complete = expected.iter().all(|expected_id| {
            done.iter().any(|value| {
                value.contains("\"complete\":true")
                    && value.contains(&format!("\"expected\":\"{expected_id}\""))
            })
        });
        if all_complete {
            eprintln!("BENCHMARK_VIEWPORT sample={}", done[0]);
            finish_ten_tab_benchmark(
                Rc::clone(&browser),
                discard,
                measure_return,
                return_live,
                close_nine,
            );
            gtk::glib::ControlFlow::Break
        } else {
            eprintln!("BENCHMARK_INCOMPLETE completed=false");
            std::process::exit(2);
        }
    });
}

fn finish_ten_tab_benchmark(
    app: Rc<RefCell<Browser>>,
    discard: bool,
    measure_return: bool,
    return_live: bool,
    close_nine: bool,
) {
    let (live_before, total) = {
        let app = app.borrow();
        (
            app.tabs.iter().filter(|tab| tab.view.is_some()).count(),
            app.tabs.len(),
        )
    };
    eprintln!("BENCHMARK_READY total_tabs={total} live_views={live_before}");
    if discard {
        loop {
            let victim = {
                let app = app.borrow();
                app.tabs
                    .iter()
                    .find(|tab| tab.id != app.active_id.unwrap_or(0) && tab.view.is_some())
                    .map(|tab| tab.id)
            };
            let Some(victim) = victim else { break };
            discard_tab(&app, victim, "Benchmark discard");
        }
        let live_after = app
            .borrow()
            .tabs
            .iter()
            .filter(|tab| tab.view.is_some())
            .count();
        eprintln!("BENCHMARK_DISCARDED live_views={live_after}");
    }
    if close_nine {
        loop {
            let victim = {
                let app = app.borrow();
                if app.tabs.len() <= 1 {
                    None
                } else {
                    app.tabs
                        .iter()
                        .find(|tab| Some(tab.id) != app.active_id)
                        .map(|tab| tab.id)
                }
            };
            let Some(victim) = victim else { break };
            close_tab(&app, victim);
        }
        let app = app.borrow();
        eprintln!(
            "BENCHMARK_CLOSED live_views={} total_tabs={}",
            app.tabs.iter().filter(|tab| tab.view.is_some()).count(),
            app.tabs.len()
        );
    }
    if measure_return {
        let target = {
            let app = app.borrow();
            app.tabs
                .iter()
                .find(|tab| tab.id != app.active_id.unwrap_or(0))
                .map(|tab| tab.id)
                .expect("ten-tab return target")
        };
        if !return_live {
            discard_tab(&app, target, "Benchmark return discard");
        }
        let started = std::time::Instant::now();
        switch_tab(&app, target);
        let result = Arc::new(Mutex::new(None::<String>));
        gtk::glib::timeout_add_local(Duration::from_millis(25), move || {
            if result.lock().unwrap().is_none() {
                let result_for_callback = Arc::clone(&result);
                with_active(&app, |tab| {
                    if let Some(view) = tab.view.as_ref() {
                        let _ = view.evaluate_script_with_callback(
                            "(() => { const e=document.getElementById('draft'); if (!e || document.readyState !== 'complete') return JSON.stringify({ready:false}); e.value='probe'; e.dispatchEvent(new Event('input',{bubbles:true})); return JSON.stringify({ready:true,accepted:e.value==='probe'}); })()",
                            move |value| {
                                *result_for_callback.lock().unwrap() = Some(value);
                            },
                        );
                    }
                });
                return gtk::glib::ControlFlow::Continue;
            }
            let value = result.lock().unwrap().take().unwrap();
            let normalized = serde_json::from_str::<String>(&value).unwrap_or(value);
            if normalized.contains("\"accepted\":true") {
                eprintln!(
                    "BENCHMARK_RETURN latency_ms={:.3} discarded={}",
                    started.elapsed().as_secs_f64() * 1000.0,
                    !return_live
                );
                gtk::glib::ControlFlow::Break
            } else {
                gtk::glib::ControlFlow::Continue
            }
        });
    }
}

fn start_live_state_acceptance(browser: Rc<RefCell<Browser>>) {
    let phase = Rc::new(std::cell::Cell::new(0_u8));
    let page_b_id = Rc::new(std::cell::Cell::new(None::<u64>));
    let result_a = Arc::new(Mutex::new(None::<String>));
    let result_b = Arc::new(Mutex::new(None::<String>));
    gtk::glib::timeout_add_local(Duration::from_millis(1200), move || match phase.get() {
        0 => {
            with_active(&browser, |tab| {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script(
                            "document.getElementById('draft').value='A unsaved'; window.scrollTo(0,420);",
                        );
                }
            });
            add_tab(&browser, fixture_url("page-b.html"));
            let id = browser.borrow().active_id.expect("new tab is active");
            page_b_id.set(Some(id));
            phase.set(1);
            gtk::glib::ControlFlow::Continue
        }
        1 => {
            with_active(&browser, |tab| {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script(
                            "document.getElementById('draft').value='B unsaved'; window.scrollTo(0,240);",
                        );
                }
            });
            let a_id = browser.borrow().tabs.first().map(|tab| tab.id).unwrap();
            switch_tab(&browser, a_id);
            phase.set(2);
            gtk::glib::ControlFlow::Continue
        }
        2 => {
            let result_a_for_callback = Arc::clone(&result_a);
            with_active(&browser, |tab| {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script_with_callback(
                            "JSON.stringify({draft:document.getElementById('draft').value,scroll:scrollY,counter:Number(document.getElementById('counter').textContent)})",
                            move |result| {
                                *result_a_for_callback.lock().unwrap() = Some(result);
                            },
                        );
                }
            });
            phase.set(3);
            gtk::glib::ControlFlow::Continue
        }
        3 => {
            let Some(result) = result_a.lock().unwrap().take() else {
                return gtk::glib::ControlFlow::Continue;
            };
            println!("ACCEPTANCE_A={result}");
            let normalized =
                serde_json::from_str::<String>(&result).unwrap_or_else(|_| result.clone());
            if !(normalized.contains("A unsaved")
                && normalized.contains("\"scroll\":420")
                && normalized.contains("\"counter\":"))
            {
                eprintln!("live-state acceptance failed for page A");
                std::process::exit(1);
            }
            switch_tab(&browser, page_b_id.get().expect("page B id"));
            phase.set(4);
            gtk::glib::ControlFlow::Continue
        }
        4 => {
            let result_b_for_callback = Arc::clone(&result_b);
            with_active(&browser, |tab| {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script_with_callback(
                        "JSON.stringify({draft:document.getElementById('draft').value,scroll:scrollY,counter:Number(document.getElementById('counter').textContent)})",
                        move |result| {
                            *result_b_for_callback.lock().unwrap() = Some(result);
                        },
                    );
                }
            });
            phase.set(5);
            gtk::glib::ControlFlow::Continue
        }
        5 => {
            let Some(result) = result_b.lock().unwrap().take() else {
                return gtk::glib::ControlFlow::Continue;
            };
            println!("ACCEPTANCE_B={result}");
            let normalized =
                serde_json::from_str::<String>(&result).unwrap_or_else(|_| result.clone());
            let ok = normalized.contains("B unsaved")
                && normalized.contains("\"scroll\":240")
                && normalized.contains("\"counter\":");
            std::process::exit(if ok { 0 } else { 1 });
        }
        _ => gtk::glib::ControlFlow::Break,
    });
}

fn wire_chrome(
    browser: &Rc<RefCell<Browser>>,
    back: gtk::Button,
    forward: gtk::Button,
    reload: gtk::Button,
    go: gtk::Button,
    new_tab: gtk::Button,
    discard: gtk::Button,
) {
    let app = Rc::clone(browser);
    back.connect_clicked(move |_| {
        with_active(&app, |tab| {
            if let Some(view) = tab.view.as_ref() {
                let _ = view.evaluate_script("history.back();");
            }
        })
    });
    let app = Rc::clone(browser);
    forward.connect_clicked(move |_| {
        with_active(&app, |tab| {
            if let Some(view) = tab.view.as_ref() {
                let _ = view.evaluate_script("history.forward();");
            }
        })
    });
    let app = Rc::clone(browser);
    reload.connect_clicked(move |_| {
        with_active(&app, |tab| {
            if let Some(view) = tab.view.as_ref() {
                let _ = view.reload();
            }
        })
    });
    let app = Rc::clone(browser);
    go.connect_clicked(move |_| navigate_from_address(&app));
    let app = Rc::clone(browser);
    browser
        .borrow()
        .address
        .connect_activate(move |_| navigate_from_address(&app));
    let app = Rc::clone(browser);
    new_tab.connect_clicked(move |_| add_tab(&app, fixture_url("page-b.html")));
    let app = Rc::clone(browser);
    discard.connect_clicked(move |_| discard_oldest_background(&app));
}

fn add_tab(browser: &Rc<RefCell<Browser>>, url: String) {
    let (id, content, tab_bar) = {
        let mut app = browser.borrow_mut();
        let id = app.next_id;
        app.next_id += 1;
        (id, app.content.clone(), app.tab_bar.clone())
    };
    let view = build_view(browser, id, &url, &content);
    let _ = view.set_visible(false);
    let tab_button = gtk::Button::with_label(&format!("Tab {}", id));
    let close_button = gtk::Button::with_label("×");
    let tab_button_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    tab_button_box.pack_start(&tab_button, false, false, 0);
    tab_button_box.pack_start(&close_button, false, false, 0);
    tab_bar.pack_start(&tab_button_box, false, false, 0);
    tab_bar.show_all();
    let state = TabState {
        id,
        title: format!("Tab {}", id),
        url: url.clone(),
        scroll_y: 0,
        form_state: String::new(),
        residency: TabResidency::Live,
        last_used: 0,
    };
    {
        let mut app = browser.borrow_mut();
        if app.tabs.is_empty() {
            app.session.tabs[0].url = url.clone();
        } else {
            app.session.add_tab(url.clone());
        }
        app.tabs.push(Tab {
            id,
            state,
            view: Some(view),
            tab_button: tab_button.clone(),
            tab_container: tab_button_box.clone(),
        });
        persist_session(&app);
    }
    let app = Rc::clone(browser);
    tab_button.connect_clicked(move |_| switch_tab(&app, id));
    let app = Rc::clone(browser);
    close_button.connect_clicked(move |_| close_tab(&app, id));
    switch_tab(browser, id);
}

fn add_metadata_tab(browser: &Rc<RefCell<Browser>>, mut state: TabState) {
    state.residency = TabResidency::RestoredUnloaded;
    let id = state.id;
    let tab_button = gtk::Button::with_label(&format!("{}  ×", state.title));
    let close_button = gtk::Button::with_label("×");
    let tab_container = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    tab_container.pack_start(&tab_button, false, false, 0);
    tab_container.pack_start(&close_button, false, false, 0);
    {
        let mut app = browser.borrow_mut();
        app.next_id = app.next_id.max(id.saturating_add(1));
        app.tab_bar.pack_start(&tab_container, false, false, 0);
        app.tabs.push(Tab {
            id,
            state,
            view: None,
            tab_button: tab_button.clone(),
            tab_container: tab_container.clone(),
        });
    }
    browser.borrow().tab_bar.show_all();
    let app = Rc::clone(browser);
    tab_button.connect_clicked(move |_| switch_tab(&app, id));
    let app = Rc::clone(browser);
    close_button.connect_clicked(move |_| close_tab(&app, id));
}

fn switch_tab(browser: &Rc<RefCell<Browser>>, id: u64) {
    let needs_materialization = browser
        .borrow()
        .tabs
        .iter()
        .find(|tab| tab.id == id)
        .map(|tab| tab.view.is_none())
        .unwrap_or(false);
    if needs_materialization {
        let (url, content) = {
            let app = browser.borrow();
            let tab = app
                .tabs
                .iter()
                .find(|tab| tab.id == id)
                .expect("tab exists");
            (tab.state.url.clone(), app.content.clone())
        };
        let view = build_view(browser, id, &url, &content);
        let mut app = browser.borrow_mut();
        if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.view = Some(view);
            tab.state.residency = TabResidency::Live;
        }
        if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.residency = TabResidency::Live;
        }
    }
    let mut app = browser.borrow_mut();
    if !app.tabs.iter().any(|tab| tab.id == id) {
        return;
    }
    app.active_id = Some(id);
    if let Some(index) = app.session.tabs.iter().position(|tab| tab.id == id) {
        app.session.active = index;
    }
    let active_url = app
        .tabs
        .iter()
        .find(|tab| tab.id == id)
        .map(|tab| tab.state.url.clone())
        .unwrap_or_default();
    for tab in &app.tabs {
        let active = tab.id == id;
        if let Some(view) = tab.view.as_ref() {
            let _ = view.set_visible(active);
        }
        tab.tab_button.set_sensitive(!active);
    }
    app.address.set_text(&active_url);
    app.status.set_text(&format!("Active tab {}", id));
    app.usage_counter = app.usage_counter.saturating_add(1);
    let usage = app.usage_counter;
    if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
        tab.state.last_used = usage;
    }
    if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
        tab.last_used = usage;
    }
    persist_session(&app);
    drop(app);
    if std::env::var_os("LUMEN_VIEWPORT_CHECK").is_some() {
        let app = Rc::clone(browser);
        gtk::glib::timeout_add_local_once(Duration::from_millis(250), move || {
            report_active_viewport(&app, "tab-activation");
        });
    }
    maybe_auto_reclaim(browser);
}

fn maybe_auto_reclaim(browser: &Rc<RefCell<Browser>>) {
    let victim = {
        let app = browser.borrow();
        let Some(limit) = app.auto_reclaim_limit else {
            return;
        };
        let Some(active_id) = app.active_id else {
            return;
        };
        choose_lru_victim(&app.session.tabs, active_id, limit).filter(|id| {
            app.tabs.iter().any(|tab| {
                tab.id == *id
                    && tab.view.is_some()
                    && allowed_navigation(&tab.state.url)
                    && tab.state.form_state.is_empty()
            })
        })
    };
    if let Some(id) = victim {
        discard_tab(browser, id, "Automatically reclaimed inactive tab");
    }
}

fn build_view(browser: &Rc<RefCell<Browser>>, id: u64, url: &str, content: &gtk::Box) -> WebView {
    let app_for_page = Rc::clone(browser);
    let app_for_title = Rc::clone(browser);
    let app_for_nav = Rc::clone(browser);
    let view = WebViewBuilder::new()
        .with_focused(false)
        .with_on_page_load_handler(move |event, loaded_url| {
            if let wry::PageLoadEvent::Finished = event {
                let mut app = app_for_page.borrow_mut();
                let mut https_action = 0_u8;
                if app.https_check_stage > 0 && loaded_url.starts_with("https://") {
                    eprintln!("HTTPS_LOAD url={loaded_url}");
                    https_action = match app.https_check_stage {
                        1 => {
                            app.https_check_stage = 2;
                            1
                        }
                        2 => {
                            app.https_check_stage = 3;
                            2
                        }
                        3 => {
                            app.https_check_stage = 4;
                            3
                        }
                        4 => {
                            app.https_check_stage = 5;
                            eprintln!("HTTPS_CHECK complete back_reload=true");
                            0
                        }
                        _ => 0,
                    };
                }
                if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.state.url = loaded_url.clone();
                    tab.state.residency = TabResidency::Live;
                }
                if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.url = loaded_url.clone();
                    tab.residency = TabResidency::Live;
                }
                persist_session(&app);
                if app.active_id == Some(id) {
                    app.address.set_text(&loaded_url);
                    app.status.set_text(if loaded_url.starts_with("https://") {
                        "Loaded HTTPS preview"
                    } else {
                        "Loaded controlled fixture"
                    });
                }
                if https_action != 0 {
                    if let Some(view) = app
                        .tabs
                        .iter()
                        .find(|tab| tab.id == id)
                        .and_then(|tab| tab.view.as_ref())
                    {
                        match https_action {
                            1 => {
                                let _ = view.evaluate_script(
                                    "(() => { const a=document.querySelector('a[href]'); if (a) a.click(); })()",
                                );
                            }
                            2 => {
                                let _ = view.evaluate_script("history.back();");
                            }
                            3 => {
                                let _ = view.reload();
                            }
                            _ => {}
                        }
                    }
                }
            }
        })
        .with_document_title_changed_handler(move |title| {
            let mut app = app_for_title.borrow_mut();
            if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
                tab.state.title = title.clone();
                tab.tab_button.set_label(&format!("{}  ×", title));
            }
            if title.starts_with("ORIGIN_") {
                eprintln!("SECURITY_{title}");
            }
            if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
                tab.title = title;
            }
            persist_session(&app);
        })
        .with_navigation_handler(move |candidate| {
            if std::env::var_os("LUMEN_PREVIEW").is_some() {
                eprintln!("NAVIGATION_REQUEST url={candidate}");
            }
            let from_remote = {
                let app = app_for_nav.borrow();
                app.active_id
                    .and_then(|active| app.tabs.iter().find(|tab| tab.id == active))
                    .map(|tab| {
                        tab.state.url.starts_with("http://")
                            || tab.state.url.starts_with("https://")
                    })
                    .unwrap_or(false)
            };
            let allowed = allowed_navigation(&candidate)
                && !(from_remote && candidate.starts_with("file://"));
            if !allowed {
                eprintln!("NAVIGATION_DENIED url={candidate}");
                app_for_nav
                    .borrow()
                    .status
                    .set_text("Navigation denied: local fixtures only");
            }
            allowed
        })
        .with_new_window_req_handler(|candidate, _| {
            eprintln!("NEW_WINDOW_DENIED url={candidate}");
            NewWindowResponse::Deny
        })
        .build_gtk(content)
        .expect("create WebKitGTK tab view");
    let native = view.webview();
    native.connect_permission_request(|_, request| {
        request.deny();
        eprintln!("PERMISSION_DENIED");
        true
    });
    native.connect_load_failed_with_tls_errors(|_, uri, _, errors| {
        eprintln!("TLS_REJECTED uri={uri} errors={errors:?}");
        false
    });
    if std::env::var_os("LUMEN_PREVIEW").is_some() {
        if let Some(context) = native.context() {
            eprintln!("WEBKIT_SANDBOX enabled={}", context.is_sandbox_enabled());
        }
    }
    let _ = view.load_url(url);
    view
}

fn discard_oldest_background(browser: &Rc<RefCell<Browser>>) {
    let app = browser.borrow();
    let id = app
        .tabs
        .iter()
        .find(|tab| tab.id != app.active_id.unwrap_or(0) && tab.view.is_some())
        .map(|tab| tab.id);
    let Some(id) = id else {
        app.status.set_text("No eligible live background tab");
        return;
    };
    drop(app);
    discard_tab(browser, id, &format!("Discarded inactive tab {}", id));
}

fn discard_tab(browser: &Rc<RefCell<Browser>>, id: u64, message: &str) {
    let mut app = browser.borrow_mut();
    if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.id == id) {
        tab.view.take();
        tab.state.residency = TabResidency::Discarded;
    }
    if let Some(tab) = app.session.tabs.iter_mut().find(|tab| tab.id == id) {
        tab.residency = TabResidency::Discarded;
    }
    persist_session(&app);
    app.status.set_text(message);
}
fn close_tab(browser: &Rc<RefCell<Browser>>, id: u64) {
    let mut app = browser.borrow_mut();
    if app.tabs.len() == 1 {
        app.status.set_text("Cannot close the final tab");
        return;
    }
    let index = match app.tabs.iter().position(|tab| tab.id == id) {
        Some(index) => index,
        None => return,
    };
    let was_active = app.active_id == Some(id);
    let closed = app.tabs.remove(index);
    if let Some(view) = closed.view {
        app.content.remove(&view.webview());
        drop(view);
    }
    app.tab_bar.remove(&closed.tab_container);
    app.session.close_tab(index);
    persist_session(&app);
    if was_active {
        let replacement = app.tabs[index.saturating_sub(1)].id;
        drop(app);
        switch_tab(browser, replacement);
    }
}
fn with_active(browser: &Rc<RefCell<Browser>>, action: impl FnOnce(&Tab)) {
    let app = browser.borrow();
    if let Some(id) = app.active_id {
        if let Some(tab) = app.tabs.iter().find(|tab| tab.id == id) {
            action(tab);
        }
    }
}
fn navigate_from_address(browser: &Rc<RefCell<Browser>>) {
    let address = browser.borrow().address.text().to_string();
    if !allowed_navigation(&address) {
        browser
            .borrow()
            .status
            .set_text("Navigation denied: local fixtures only");
        return;
    }
    with_active(browser, |tab| {
        if let Some(view) = tab.view.as_ref() {
            let _ = view.load_url(&address);
        }
    });
}
fn allowed_navigation(url: &str) -> bool {
    if url.starts_with("file://") {
        let candidate = PathBuf::from(url.trim_start_matches("file://"));
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        return std::fs::canonicalize(candidate)
            .ok()
            .zip(std::fs::canonicalize(fixture_root).ok())
            .is_some_and(|(candidate, root)| candidate.starts_with(root));
    }
    if url.starts_with("https://") {
        return std::env::var("LUMEN_PREVIEW").as_deref() == Ok("1")
            && std::env::var("LUMEN_ENABLE_NETWORK").is_ok();
    }
    (url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost"))
        && std::env::var("LUMEN_PREVIEW").as_deref() == Ok("1")
        && std::env::var("LUMEN_ENABLE_NETWORK").is_ok()
}
fn fixture_url(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    format!("file://{}", path.display())
}

fn persist_session(browser: &Browser) {
    let path = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("lumen-browser-session.json");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = save_session_atomic(&path, &browser.session);
}

fn load_session() -> Option<SessionState> {
    let path = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("lumen-browser-session.json");
    let input = std::fs::read_to_string(path).ok()?;
    lumen_browser::decode_session(&input).ok()
}
