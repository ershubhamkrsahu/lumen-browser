use super::*;

pub(super) struct ReactChrome {
    pub(super) views: Rc<RefCell<Vec<WebView>>>,
}

pub(super) fn install_react_chrome(
    browser: &Rc<RefCell<Browser>>,
    root: &gtk::Box,
    native_chrome: &gtk::Box,
    content: &gtk::Box,
) -> wry::Result<ReactChrome> {
    root.remove(native_chrome);
    root.remove(content);
    root.set_vexpand(true);
    content.set_vexpand(true);
    let content_overlay = gtk::Overlay::new();
    content_overlay.set_vexpand(true);
    content_overlay.set_hexpand(true);
    content_overlay.add(content);
    let settings_host = gtk::Box::new(gtk::Orientation::Vertical, 0);
    settings_host.set_widget_name("lumen-settings-host");
    settings_host.set_vexpand(true);
    settings_host.set_hexpand(true);
    settings_host.hide();
    content_overlay.add_overlay(&settings_host);
    let find_host = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    find_host.set_widget_name("lumen-find-bar");
    find_host.style_context().add_class("lumen-find-bar");
    find_host.set_halign(gtk::Align::End);
    find_host.set_valign(gtk::Align::Start);
    find_host.set_margin_top(12);
    find_host.set_margin_end(12);
    let find_entry = gtk::Entry::new();
    find_entry.set_width_chars(24);
    find_entry.set_placeholder_text(Some("Find in page"));
    if let Some(accessible) = find_entry.accessible() {
        accessible.set_name("Find in page");
    }
    let find_count = gtk::Label::new(Some("0 matches"));
    let find_previous = icon_button("go-up-symbolic", "Previous match");
    let find_next = icon_button("go-down-symbolic", "Next match");
    let find_close = icon_button("window-close-symbolic", "Close find bar");
    find_host.pack_start(&find_entry, false, false, 0);
    find_host.pack_start(&find_count, false, false, 0);
    find_host.pack_start(&find_previous, false, false, 0);
    find_host.pack_start(&find_next, false, false, 0);
    find_host.pack_start(&find_close, false, false, 0);
    find_host.set_visible(false);
    content_overlay.add_overlay(&find_host);
    browser.borrow_mut().find_ui = Some(FindUi {
        host: find_host.clone(),
        entry: find_entry.clone(),
        count: find_count,
        active_tab: Rc::new(std::cell::Cell::new(None)),
    });
    let app = Rc::clone(browser);
    find_entry.connect_changed(move |_| perform_find(&app, false));
    let app = Rc::clone(browser);
    find_previous.connect_clicked(move |_| perform_find(&app, true));
    let app = Rc::clone(browser);
    find_next.connect_clicked(move |_| perform_find(&app, false));
    let app = Rc::clone(browser);
    find_close.connect_clicked(move |_| close_find(&app));
    let app = Rc::clone(browser);
    find_entry.connect_key_press_event(move |_, event| {
        let key = event.keyval().name().unwrap_or_default();
        if key == "Escape" {
            close_find(&app);
            return gtk::glib::Propagation::Stop;
        }
        if key == "Return" || key == "KP_Enter" {
            perform_find(
                &app,
                event.state().contains(gtk::gdk::ModifierType::SHIFT_MASK),
            );
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });
    let root_overlay = gtk::Overlay::new();
    root_overlay.set_vexpand(true);
    root_overlay.set_hexpand(true);
    let docked_vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
    docked_vbox.set_vexpand(true);
    docked_vbox.set_hexpand(true);
    let initial_prefs = browser.borrow().preferences.clone();
    let initial_auto_toolbar = initial_prefs.minimal_chrome;
    let toolbar_spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    toolbar_spacer.set_hexpand(true);
    toolbar_spacer.set_size_request(
        -1,
        if initial_auto_toolbar {
            0
        } else {
            toolbar_height(&initial_prefs)
        },
    );
    let body_overlay = gtk::Overlay::new();
    body_overlay.set_vexpand(true);
    body_overlay.set_hexpand(true);
    let docked_hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    docked_hbox.set_vexpand(true);
    docked_hbox.set_hexpand(true);
    let sidebar_spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sidebar_spacer.set_vexpand(true);
    sidebar_spacer.set_size_request(
        if initial_prefs.minimal_chrome {
            0
        } else if initial_prefs.sidebar_collapsed || initial_prefs.layout == "compact" {
            initial_prefs.sidebar_collapsed_width as i32
        } else {
            initial_prefs.sidebar_width as i32
        },
        -1,
    );
    if initial_prefs.sidebar_side == "right" {
        docked_hbox.pack_start(&content_overlay, true, true, 0);
        docked_hbox.pack_start(&sidebar_spacer, false, true, 0);
    } else {
        docked_hbox.pack_start(&sidebar_spacer, false, true, 0);
        docked_hbox.pack_start(&content_overlay, true, true, 0);
    }
    body_overlay.add(&docked_hbox);

    let side_sensor = gtk::EventBox::new();
    side_sensor.set_widget_name("lumen-side-sensor");
    side_sensor.set_visible_window(false);
    side_sensor.set_size_request(6, -1);
    side_sensor.set_valign(gtk::Align::Fill);
    side_sensor.set_halign(if initial_prefs.sidebar_side == "right" {
        gtk::Align::End
    } else {
        gtk::Align::Start
    });
    side_sensor.add_events(
        gtk::gdk::EventMask::ENTER_NOTIFY_MASK | gtk::gdk::EventMask::LEAVE_NOTIFY_MASK,
    );

    let sidebar_host = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sidebar_host.set_widget_name("lumen-sidebar-host");
    sidebar_host.set_vexpand(true);
    sidebar_host.set_hexpand(false);
    sidebar_host.set_valign(gtk::Align::Fill);
    sidebar_host.set_halign(if initial_prefs.sidebar_side == "right" {
        gtk::Align::End
    } else {
        gtk::Align::Start
    });
    sidebar_host.set_size_request(
        if initial_prefs.minimal_chrome
            || (!initial_prefs.sidebar_collapsed && initial_prefs.layout != "compact")
        {
            initial_prefs.sidebar_width as i32
        } else {
            initial_prefs.sidebar_collapsed_width as i32
        },
        -1,
    );
    body_overlay.add_overlay(&side_sensor);
    body_overlay.add_overlay(&sidebar_host);

    docked_vbox.pack_start(&toolbar_spacer, false, false, 0);
    docked_vbox.pack_start(&body_overlay, true, true, 0);
    root_overlay.add(&docked_vbox);

    let top_sensor = gtk::EventBox::new();
    top_sensor.set_widget_name("lumen-top-sensor");
    top_sensor.set_visible_window(false);
    top_sensor.set_size_request(-1, 6);
    top_sensor.set_valign(gtk::Align::Start);
    top_sensor.set_halign(gtk::Align::Fill);
    top_sensor.add_events(
        gtk::gdk::EventMask::ENTER_NOTIFY_MASK | gtk::gdk::EventMask::LEAVE_NOTIFY_MASK,
    );

    let toolbar_host = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    toolbar_host.set_widget_name("lumen-toolbar-host");
    toolbar_host.set_size_request(-1, toolbar_height(&initial_prefs));
    toolbar_host.set_hexpand(true);
    toolbar_host.set_vexpand(false);
    toolbar_host.set_valign(gtk::Align::Start);
    toolbar_host.set_halign(gtk::Align::Fill);

    root_overlay.add_overlay(&top_sensor);
    root_overlay.add_overlay(&toolbar_host);
    let loading_bar = gtk::ProgressBar::new();
    loading_bar.set_widget_name("lumen-loading-bar");
    loading_bar.set_size_request(-1, 3);
    loading_bar.hide();
    root_overlay.add_overlay(&loading_bar);
    root_overlay.set_overlay_pass_through(&loading_bar, true);
    let hovered_link = gtk::Label::new(None);
    hovered_link.set_widget_name("lumen-link-preview");
    hovered_link.set_halign(gtk::Align::Start);
    hovered_link.set_valign(gtk::Align::End);
    hovered_link.set_margin_start(12);
    hovered_link.set_margin_bottom(12);
    hovered_link.set_max_width_chars(90);
    hovered_link.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    hovered_link.hide();
    root_overlay.add_overlay(&hovered_link);
    root_overlay.set_overlay_pass_through(&hovered_link, true);
    {
        let tb_ref = toolbar_host.clone();
        let ts_ref = top_sensor.clone();
        let progress_ref = loading_bar.clone();
        let app_weak = Rc::downgrade(browser);
        root_overlay.connect_get_child_position(move |ov, widget| {
            let w = ov.allocated_width().max(1);
            if widget == ts_ref.upcast_ref::<gtk::Widget>() {
                return Some(gtk::Rectangle::new(0, 0, w, 6));
            }
            if widget == tb_ref.upcast_ref::<gtk::Widget>() {
                let h = app_weak
                    .upgrade()
                    .map(|app| toolbar_height(&app.borrow().preferences))
                    .unwrap_or_else(|| widget.height_request().max(38));
                return Some(gtk::Rectangle::new(0, 0, w, h));
            }
            if widget == progress_ref.upcast_ref::<gtk::Widget>() {
                let y = if tb_ref.is_visible() {
                    tb_ref.allocated_height().max(0)
                } else {
                    0
                };
                return Some(gtk::Rectangle::new(0, y, w, 3));
            }
            None
        });
    }
    let sb_top_offset = Rc::new(std::cell::Cell::new(0_i32));
    {
        let sb_ref = sidebar_host.clone();
        let ss_ref = side_sensor.clone();
        let sb_top = sb_top_offset.clone();
        let app_weak = Rc::downgrade(browser);
        body_overlay.connect_get_child_position(move |ov, widget| {
            let ow = ov.allocated_width().max(1);
            let oh = ov.allocated_height().max(1);
            let right = app_weak
                .upgrade()
                .is_some_and(|app| app.borrow().preferences.sidebar_side == "right");
            if widget == ss_ref.upcast_ref::<gtk::Widget>() {
                let x = if right { (ow - 6).max(0) } else { 0 };
                return Some(gtk::Rectangle::new(x, 0, 6, oh));
            }
            if widget == sb_ref.upcast_ref::<gtk::Widget>() {
                let top = sb_top.get();
                let sw = sb_ref.width_request().max(1).min(ow);
                let x = if right { (ow - sw).max(0) } else { 0 };
                return Some(gtk::Rectangle::new(x, top, sw, (oh - top).max(1)));
            }
            None
        });
    }
    root.pack_start(&root_overlay, true, true, 0);

    {
        let mut app = browser.borrow_mut();
        app.tab_search_anchor = Some(content_overlay.clone().upcast());
        app.toolbar_host = Some(toolbar_host.clone());
        app.loading_bar = Some(loading_bar.clone());
        app.hovered_link = Some(hovered_link.clone());
        app.sidebar_host = Some(sidebar_host.clone());
        app.top_sensor = Some(top_sensor.clone());
        app.side_sensor = Some(side_sensor.clone());
    }

    let shell_views = Rc::new(RefCell::new(Vec::<WebView>::new()));
    let toolbar = build_shell_view(browser, &toolbar_host, "toolbar", Rc::clone(&shell_views));
    let toolbar_webview = toolbar.webview().clone();
    toolbar_webview.set_vexpand(false);
    toolbar_webview.set_valign(gtk::Align::Start);
    toolbar_webview.set_size_request(-1, toolbar_height(&initial_prefs));
    trace_shell_pointer(&toolbar);
    let sidebar = build_shell_view(browser, &sidebar_host, "sidebar", Rc::clone(&shell_views));
    let sidebar_webview = sidebar.webview().clone();
    sidebar_webview.set_hexpand(false);
    trace_shell_pointer(&sidebar);

    let side_gtk_hovered = Rc::new(std::cell::Cell::new(false));
    let side_hold_until = Rc::new(std::cell::Cell::new(None::<std::time::Instant>));
    let top_gtk_hovered = Rc::new(std::cell::Cell::new(false));
    let top_hold_until = Rc::new(std::cell::Cell::new(None::<std::time::Instant>));
    let win_pointer_inside = Rc::new(std::cell::Cell::new(false));
    let last_dev_pos = Rc::new(std::cell::Cell::new((0_i32, 0_i32)));

    if let Some(gtk_win) = browser.borrow().gtk_window.as_ref() {
        gtk_win.add_events(
            gtk::gdk::EventMask::ENTER_NOTIFY_MASK
                | gtk::gdk::EventMask::LEAVE_NOTIFY_MASK
                | gtk::gdk::EventMask::POINTER_MOTION_MASK,
        );
        let inside = win_pointer_inside.clone();
        gtk_win.connect_enter_notify_event(move |_, _| {
            inside.set(true);
            gtk::glib::Propagation::Proceed
        });
        let inside = win_pointer_inside.clone();
        gtk_win.connect_motion_notify_event(move |_, _| {
            inside.set(true);
            gtk::glib::Propagation::Proceed
        });
        let inside = win_pointer_inside.clone();
        let top_h = top_gtk_hovered.clone();
        let side_h = side_gtk_hovered.clone();
        let top_hold = top_hold_until.clone();
        let side_hold = side_hold_until.clone();
        let app_weak = Rc::downgrade(browser);
        gtk_win.connect_leave_notify_event(move |_, event| {
            if matches!(
                event.detail(),
                gtk::gdk::NotifyType::Nonlinear | gtk::gdk::NotifyType::NonlinearVirtual
            ) && event.mode() == gtk::gdk::CrossingMode::Normal
            {
                inside.set(false);
                top_h.set(false);
                side_h.set(false);
                top_hold.set(None);
                side_hold.set(None);
                if let Some(app) = app_weak.upgrade() {
                    let mut app = app.borrow_mut();
                    app.toolbar_hovered = false;
                    app.sidebar_hovered = false;
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }

    {
        let hover = side_gtk_hovered.clone();
        let inside = win_pointer_inside.clone();
        sidebar.webview().connect_enter_notify_event(move |_, _| {
            hover.set(true);
            inside.set(true);
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let hover = side_gtk_hovered.clone();
        let hold = side_hold_until.clone();
        let app_weak = Rc::downgrade(browser);
        sidebar
            .webview()
            .connect_leave_notify_event(move |_, event| {
                if event.detail() != gtk::gdk::NotifyType::Inferior {
                    hover.set(false);
                    if let Some(app) = app_weak.upgrade() {
                        app.borrow_mut().sidebar_hovered = false;
                    }
                    let next = std::time::Instant::now() + Duration::from_millis(120);
                    if hold.get().is_none_or(|cur| cur < next) {
                        hold.set(Some(next));
                    }
                }
                gtk::glib::Propagation::Proceed
            });
    }
    {
        let app_weak = Rc::downgrade(browser);
        let hold = side_hold_until.clone();
        let host_weak = sidebar_host.downgrade();
        let sensor_weak = side_sensor.downgrade();
        let inside = win_pointer_inside.clone();
        side_sensor.connect_enter_notify_event(move |_, _| {
            inside.set(true);
            if let Some(app) = app_weak.upgrade() {
                if app.borrow().preferences.minimal_chrome {
                    hold.set(Some(std::time::Instant::now() + Duration::from_millis(240)));
                    let width = app.borrow().preferences.sidebar_width as i32;
                    if let Some(host) = host_weak.upgrade() {
                        host.set_size_request(width, -1);
                        host.show_all();
                        host.queue_resize();
                    }
                    if let Some(sensor) = sensor_weak.upgrade() {
                        sensor.hide();
                    }
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }

    {
        let app_weak = Rc::downgrade(browser);
        toolbar_webview.add_events(gtk::gdk::EventMask::BUTTON_PRESS_MASK);
        toolbar_webview.connect_button_press_event(move |_, event| {
            if event.button() == 1 {
                if let Some(app) = app_weak.upgrade() {
                    app.borrow_mut().last_toolbar_press =
                        (event.root().0 as i32, event.root().1 as i32, event.time());
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let hover = top_gtk_hovered.clone();
        let inside = win_pointer_inside.clone();
        toolbar_webview.connect_enter_notify_event(move |_, _| {
            hover.set(true);
            inside.set(true);
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let app_weak = Rc::downgrade(browser);
        toolbar_webview.connect_focus_out_event(move |_, _| {
            if let Some(app) = app_weak.upgrade() {
                let mut app = app.borrow_mut();
                if !app.chrome_popup_open {
                    app.chrome_focused = false;
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let hover = top_gtk_hovered.clone();
        let hold = top_hold_until.clone();
        let app_weak = Rc::downgrade(browser);
        toolbar_webview.connect_leave_notify_event(move |_, event| {
            if event.detail() != gtk::gdk::NotifyType::Inferior {
                hover.set(false);
                if let Some(app) = app_weak.upgrade() {
                    app.borrow_mut().toolbar_hovered = false;
                }
                let next = std::time::Instant::now() + Duration::from_millis(120);
                if hold.get().is_none_or(|cur| cur < next) {
                    hold.set(Some(next));
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let app_weak = Rc::downgrade(browser);
        let hold = top_hold_until.clone();
        let host_weak = toolbar_host.downgrade();
        let sensor_weak = top_sensor.downgrade();
        let inside = win_pointer_inside.clone();
        top_sensor.connect_enter_notify_event(move |_, _| {
            inside.set(true);
            if let Some(app) = app_weak.upgrade() {
                let prefs = app.borrow().preferences.clone();
                if prefs.minimal_chrome {
                    hold.set(Some(std::time::Instant::now() + Duration::from_millis(240)));
                    if let Some(host) = host_weak.upgrade() {
                        host.set_size_request(-1, toolbar_height(&prefs));
                        host.show_all();
                    }
                    if let Some(sensor) = sensor_weak.upgrade() {
                        sensor.hide();
                    }
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }

    let settings = build_shell_view(browser, &settings_host, "settings", Rc::clone(&shell_views));
    settings_host.hide();
    shell_views.borrow_mut().push(toolbar);
    shell_views.borrow_mut().push(sidebar);
    shell_views.borrow_mut().push(settings);
    browser.borrow_mut().shell_views = Some(Rc::clone(&shell_views));
    browser.borrow_mut().settings_host = Some(settings_host);
    broadcast_shell_state(browser, &shell_views);

    let weak = Rc::downgrade(browser);
    let toolbar_weak = toolbar_host.downgrade();
    let toolbar_spacer_weak = toolbar_spacer.downgrade();
    let top_sensor_weak = top_sensor.downgrade();
    let sidebar_weak = sidebar_host.downgrade();
    let sidebar_spacer_weak = sidebar_spacer.downgrade();
    let side_sensor_weak = side_sensor.downgrade();
    let docked_hbox_weak = docked_hbox.downgrade();
    let body_overlay_weak = body_overlay.downgrade();
    let root_overlay_weak = root_overlay.downgrade();
    let views_weak = Rc::downgrade(&shell_views);
    let was_minimal = Rc::new(std::cell::Cell::new(initial_prefs.minimal_chrome));
    gtk::glib::timeout_add_local(Duration::from_millis(16), move || {
        let (
            Some(app_rc),
            Some(toolbar_host),
            Some(toolbar_spacer),
            Some(top_sensor),
            Some(sidebar_host),
            Some(sidebar_spacer),
            Some(side_sensor),
            Some(docked_hbox),
            Some(body_overlay),
        ) = (
            weak.upgrade(),
            toolbar_weak.upgrade(),
            toolbar_spacer_weak.upgrade(),
            top_sensor_weak.upgrade(),
            sidebar_weak.upgrade(),
            sidebar_spacer_weak.upgrade(),
            side_sensor_weak.upgrade(),
            docked_hbox_weak.upgrade(),
            body_overlay_weak.upgrade(),
        )
        else {
            return gtk::glib::ControlFlow::Break;
        };

        let now = std::time::Instant::now();
        let prefs = app_rc.borrow().preferences.clone();
        let minimal = prefs.minimal_chrome;
        if !was_minimal.get() && minimal {
            top_gtk_hovered.set(false);
            side_gtk_hovered.set(false);
            top_hold_until.set(None);
            side_hold_until.set(None);
            let mut app = app_rc.borrow_mut();
            app.toolbar_hovered = false;
            app.sidebar_hovered = false;
            app.chrome_focused = false;
            app.chrome_popup_open = false;
        }
        was_minimal.set(minimal);
        let auto_toolbar = minimal;
        let tb_height = toolbar_height(&prefs);
        let is_collapsed_pref = prefs.sidebar_collapsed || prefs.layout == "compact";
        let sidebar_side_align = if prefs.sidebar_side == "right" {
            gtk::Align::End
        } else {
            gtk::Align::Start
        };

        if !auto_toolbar {
            top_hold_until.set(None);
        } else if top_hold_until.get().is_some_and(|until| now >= until) {
            top_hold_until.set(None);
        }
        if !minimal {
            side_hold_until.set(None);
        } else if side_hold_until.get().is_some_and(|until| now >= until) {
            side_hold_until.set(None);
        }
        if !minimal && !prefs.sidebar_hover {
            side_hold_until.set(None);
        }

        let top_holding = top_hold_until.get().is_some_and(|until| now < until);
        let side_holding = side_hold_until.get().is_some_and(|until| now < until);

        // Never hold the browser state borrow across GTK show/hide calls: hiding
        // a focused widget emits focus-out synchronously, and those callbacks
        // borrow the same state.
        let (
            gtk_window,
            mut toolbar_hovered,
            mut sidebar_hovered,
            chrome_focused,
            chrome_popup_open,
        ) = {
            let app = app_rc.borrow();
            (
                app.gtk_window.clone(),
                app.toolbar_hovered,
                app.sidebar_hovered,
                app.chrome_focused,
                app.chrome_popup_open,
            )
        };

        let (ptr_in_top_edge, ptr_in_toolbar, ptr_in_side_edge, ptr_in_sidebar) = gtk_window
            .as_ref()
            .and_then(|win| {
                let gdk_win = win.window()?;
                let seat = gdk_win.display().default_seat()?;
                let pointer = seat.pointer()?;
                let (_subwin, px, py, _) = gdk_win.device_position(&pointer);
                let win_w = win.allocated_width();
                let win_h = win.allocated_height();
                if (px, py) != last_dev_pos.get() && (px, py) != (0, 0) {
                    last_dev_pos.set((px, py));
                    if px >= 0 && py >= 0 && px < win_w && py < win_h {
                        win_pointer_inside.set(true);
                    }
                }
                if !win_pointer_inside.get() || px < 0 || py < 0 || px >= win_w || py >= win_h {
                    win_pointer_inside.set(false);
                    top_gtk_hovered.set(false);
                    side_gtk_hovered.set(false);
                    return Some((false, false, false, false));
                }
                let bands = chrome_hover_bands(
                    px,
                    py,
                    win_w,
                    tb_height,
                    sidebar_host.width_request(),
                    sb_top_offset.get(),
                    sidebar_host.is_visible(),
                    prefs.sidebar_side == "right",
                    6,
                );
                Some((
                    bands.top_edge,
                    bands.toolbar,
                    bands.side_edge,
                    bands.sidebar,
                ))
            })
            .unwrap_or((false, false, false, false));

        let ptr_in_win = win_pointer_inside.get();
        // The revealed sidebar owns the pointer wherever it is, including its
        // header inside the top toolbar band. Letting the toolbar react there
        // pushes the sidebar down under the cursor and starts a reveal loop.
        let sidebar_priority = minimal && ptr_in_win && ptr_in_sidebar;
        if sidebar_priority {
            top_gtk_hovered.set(false);
            top_hold_until.set(None);
            toolbar_hovered = false;
        }
        if ptr_in_win && !ptr_in_toolbar && !chrome_popup_open {
            top_gtk_hovered.set(false);
            toolbar_hovered = false;
        }
        if ptr_in_win && !ptr_in_sidebar {
            side_gtk_hovered.set(false);
            sidebar_hovered = false;
        }
        let toolbar_visible = !auto_toolbar
            || chrome_focused
            || chrome_popup_open
            || (!sidebar_priority
                && ((ptr_in_win
                    && (top_gtk_hovered.get()
                        || toolbar_hovered
                        || ptr_in_top_edge
                        || (toolbar_host.is_visible() && ptr_in_toolbar)))
                    || top_holding));

        let sidebar_hover_active = (ptr_in_win
            && (side_gtk_hovered.get()
                || sidebar_hovered
                || ptr_in_side_edge
                || (sidebar_host.is_visible() && ptr_in_sidebar)))
            || side_holding;
        let sidebar_visible = !minimal || sidebar_hover_active;
        let sidebar_expanded = if minimal {
            sidebar_hover_active
        } else {
            !is_collapsed_pref
                || (prefs.sidebar_hover
                    && (side_gtk_hovered.get() || sidebar_hovered || ptr_in_sidebar))
        };

        let target_toolbar_spacer = if auto_toolbar { 0 } else { tb_height };
        if toolbar_spacer.height_request() != target_toolbar_spacer {
            toolbar_spacer.set_size_request(-1, target_toolbar_spacer);
        }
        if auto_toolbar && toolbar_spacer.is_visible() {
            toolbar_spacer.hide();
        } else if !auto_toolbar && !toolbar_spacer.is_visible() {
            toolbar_spacer.show();
        }
        if toolbar_host.height_request() != tb_height {
            toolbar_host.set_size_request(-1, tb_height);
            toolbar_webview.set_size_request(-1, tb_height);
        }
        if toolbar_visible {
            if !toolbar_host.is_visible() {
                toolbar_host.show_all();
            }
            if top_sensor.is_visible() {
                top_sensor.hide();
            }
        } else {
            if toolbar_host.is_visible() {
                toolbar_host.hide();
                top_gtk_hovered.set(false);
                toolbar_hovered = false;
            }
            if auto_toolbar && !top_sensor.is_visible() {
                top_sensor.show();
            } else if !auto_toolbar && top_sensor.is_visible() {
                top_sensor.hide();
            }
        }

        if side_sensor.halign() != sidebar_side_align {
            side_sensor.set_halign(sidebar_side_align);
        }
        if sidebar_host.halign() != sidebar_side_align {
            sidebar_host.set_halign(sidebar_side_align);
        }
        let target_sidebar_margin_top = if auto_toolbar && toolbar_visible {
            tb_height
        } else {
            0
        };
        if sb_top_offset.get() != target_sidebar_margin_top {
            sb_top_offset.set(target_sidebar_margin_top);
            sidebar_host.queue_resize();
        }

        let target_sidebar_spacer = if minimal {
            0
        } else if is_collapsed_pref {
            prefs.sidebar_collapsed_width as i32
        } else {
            prefs.sidebar_width as i32
        };
        if sidebar_spacer.width_request() != target_sidebar_spacer {
            sidebar_spacer.set_size_request(target_sidebar_spacer, -1);
        }
        if minimal && sidebar_spacer.is_visible() {
            sidebar_spacer.hide();
        } else if !minimal && !sidebar_spacer.is_visible() {
            sidebar_spacer.show();
        }
        docked_hbox.reorder_child(
            &sidebar_spacer,
            if prefs.sidebar_side == "right" { 1 } else { 0 },
        );

        let target_sidebar_width = if sidebar_expanded {
            prefs.sidebar_width as i32
        } else {
            prefs.sidebar_collapsed_width as i32
        };
        if sidebar_visible {
            if !sidebar_host.is_visible() {
                sidebar_host.set_size_request(target_sidebar_width, -1);
                sidebar_webview.set_size_request(target_sidebar_width, -1);
                sidebar_host.show_all();
                sidebar_host.queue_resize();
                body_overlay.queue_resize();
            } else {
                let current = sidebar_host.width_request();
                if current != target_sidebar_width || sidebar_host.allocated_width() != current {
                    let animated =
                        gtk::Settings::default().is_some_and(|s| s.is_gtk_enable_animations());
                    let next = if animated && (target_sidebar_width - current).abs() > 2 {
                        current + ((target_sidebar_width - current) as f64 * 0.25).round() as i32
                    } else {
                        target_sidebar_width
                    };
                    sidebar_host.set_size_request(next, -1);
                    sidebar_webview.set_size_request(next, -1);
                    sidebar_host.queue_resize();
                    body_overlay.queue_resize();
                }
            }
            if side_sensor.is_visible() {
                side_sensor.hide();
            }
        } else {
            if sidebar_host.is_visible() {
                sidebar_host.hide();
                side_gtk_hovered.set(false);
                sidebar_hovered = false;
            }
            if minimal && !side_sensor.is_visible() {
                side_sensor.show();
            } else if !minimal && side_sensor.is_visible() {
                side_sensor.hide();
            }
        }

        let next_sidebar_revealed = if minimal {
            sidebar_visible
        } else {
            is_collapsed_pref && sidebar_expanded
        };
        let next_toolbar_revealed = toolbar_visible;
        let state_changed = {
            let mut app = app_rc.borrow_mut();
            app.toolbar_hovered = toolbar_hovered;
            app.sidebar_hovered = sidebar_hovered;
            let changed = app.sidebar_revealed != next_sidebar_revealed
                || app.toolbar_revealed != next_toolbar_revealed;
            app.sidebar_revealed = next_sidebar_revealed;
            app.toolbar_revealed = next_toolbar_revealed;
            changed
        };
        if state_changed {
            if let Some(root_overlay) = root_overlay_weak.upgrade() {
                root_overlay.queue_resize();
            }
            if let Some(views) = views_weak.upgrade() {
                broadcast_shell_state(&app_rc, &views);
            }
        }
        gtk::glib::ControlFlow::Continue
    });
    layout_probe::install(browser, &root, &shell_views);
    Ok(ReactChrome { views: shell_views })
}
