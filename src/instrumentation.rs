use super::*;
use std::sync::{Arc, Mutex};

pub(super) fn start_https_check(browser: Rc<RefCell<Browser>>) {
    gtk::glib::timeout_add_local_once(Duration::from_millis(1200), move || {
        browser.borrow_mut().https_check_stage = 1;
        let target =
            std::env::var("LUMEN_HTTPS_URL").unwrap_or_else(|_| "https://example.com".to_string());
        browser.borrow().address.set_text(&target);
        navigate_from_address(&browser);
    });
}

pub(super) fn start_viewport_check(browser: Rc<RefCell<Browser>>) {
    gtk::glib::timeout_add_local_once(Duration::from_millis(1500), move || {
        report_active_viewport(&browser, "launch");
    });
}

pub(super) fn report_active_viewport(browser: &Rc<RefCell<Browser>>, reason: &'static str) {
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

pub(super) fn start_ten_tab_benchmark(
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

pub(super) fn start_live_state_acceptance(browser: Rc<RefCell<Browser>>) {
    let phase = Rc::new(std::cell::Cell::new(0_u8));
    let page_b_id = Rc::new(std::cell::Cell::new(None::<u64>));
    let result_a = Arc::new(Mutex::new(None::<String>));
    let result_b = Arc::new(Mutex::new(None::<String>));
    gtk::glib::timeout_add_local(Duration::from_millis(1200), move || match phase.get() {
        0 => {
            with_active(&browser, |tab| {
                if let Some(view) = tab.view.as_ref() {
                    let _ = view.evaluate_script(
                            "document.getElementById('draft').value='A unsaved'; window.scrollTo(0,420); window.__lumenExpectedScroll=scrollY;",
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
                            "document.getElementById('draft').value='B unsaved'; window.scrollTo(0,240); window.__lumenExpectedScroll=scrollY;",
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
                            "JSON.stringify({draft:document.getElementById('draft').value,scroll:scrollY,expectedScroll:window.__lumenExpectedScroll,counter:Number(document.getElementById('counter').textContent)})",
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
            let parsed = serde_json::from_str::<serde_json::Value>(&normalized).ok();
            let ok = parsed.as_ref().is_some_and(|value| {
                value.get("draft").and_then(serde_json::Value::as_str) == Some("A unsaved")
                    && value
                        .get("counter")
                        .and_then(serde_json::Value::as_u64)
                        .is_some()
                    && value
                        .get("scroll")
                        .and_then(serde_json::Value::as_i64)
                        .is_some_and(|scroll| {
                            scroll > 0
                                && value
                                    .get("expectedScroll")
                                    .and_then(serde_json::Value::as_i64)
                                    == Some(scroll)
                        })
            });
            if !ok {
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
                        "JSON.stringify({draft:document.getElementById('draft').value,scroll:scrollY,expectedScroll:window.__lumenExpectedScroll,counter:Number(document.getElementById('counter').textContent)})",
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
            let parsed = serde_json::from_str::<serde_json::Value>(&normalized).ok();
            let ok = parsed.as_ref().is_some_and(|value| {
                value.get("draft").and_then(serde_json::Value::as_str) == Some("B unsaved")
                    && value
                        .get("counter")
                        .and_then(serde_json::Value::as_u64)
                        .is_some()
                    && value
                        .get("scroll")
                        .and_then(serde_json::Value::as_i64)
                        .is_some_and(|scroll| {
                            scroll > 0
                                && value
                                    .get("expectedScroll")
                                    .and_then(serde_json::Value::as_i64)
                                    == Some(scroll)
                        })
            });
            std::process::exit(if ok { 0 } else { 1 });
        }
        _ => gtk::glib::ControlFlow::Break,
    });
}
