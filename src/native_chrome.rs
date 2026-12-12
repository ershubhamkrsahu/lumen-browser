use super::*;

pub(super) fn icon_button(icon: &str, label: &str) -> gtk::Button {
    let button = gtk::Button::from_icon_name(Some(icon), gtk::IconSize::Button);
    button.set_tooltip_text(Some(label));
    if let Some(accessible) = button.accessible() {
        accessible.set_name(label);
    }
    button
}

fn system_prefers_dark() -> bool {
    static SYSTEM_DARK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SYSTEM_DARK.get_or_init(|| {
        gtk::Settings::default()
            .map(|settings| {
                let name = settings.gtk_theme_name().unwrap_or_default();
                settings.is_gtk_application_prefer_dark_theme()
                    || name.to_ascii_lowercase().contains("dark")
            })
            .unwrap_or(false)
    })
}

pub(super) fn apply_native_widget_theme<W: IsA<gtk::Widget>>(
    widget: &W,
    preferences: &Preferences,
) {
    let context = widget.style_context();
    for theme in ["system", "system-light", "system-dark", "light", "dark"] {
        context.remove_class(&format!("lumen-{theme}"));
    }
    let dark = if preferences.theme == "system" {
        system_prefers_dark()
    } else {
        preferences.theme == "dark"
    };
    // Keep native widgets (menu popover, find bar) on the same light/dark side
    // as the React chrome instead of inheriting the desktop GTK theme.
    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(dark);
    }
    let theme_class = if preferences.theme == "system" {
        if dark {
            "lumen-system-dark".to_string()
        } else {
            "lumen-system-light".to_string()
        }
    } else {
        format!("lumen-{}", preferences.theme)
    };
    context.add_class(&theme_class);
    if preferences.transparency {
        context.add_class("lumen-translucent");
    } else {
        context.remove_class("lumen-translucent");
    }
}

pub(super) fn toolbar_height(preferences: &Preferences) -> i32 {
    if preferences.text_size == "large" {
        46
    } else if preferences.density == "compact" {
        38
    } else {
        44
    }
}

pub(super) fn trace_shell_pointer(view: &WebView) {
    if std::env::var_os("LUMEN_TRACE_POINTER").is_none() {
        return;
    }
    view.webview()
        .add_events(gtk::gdk::EventMask::BUTTON_PRESS_MASK);
    view.webview().connect_button_press_event(|_, event| {
        eprintln!(
            "POINTER_TRACE stage=gtk-hit button={} x={:.0} y={:.0}",
            event.button(),
            event.position().0,
            event.position().1
        );
        gtk::glib::Propagation::Proceed
    });
}

pub(super) fn install_chrome_css() {
    let provider = gtk::CssProvider::new();
    let css = r#"
        window.lumen-native-window { background-color: transparent; }
        #lumen-top-sensor, #lumen-side-sensor { background-color: transparent; background-image: none; border: none; box-shadow: none; }
        .lumen-translucent { background-color: alpha(@theme_bg_color, 0.86); background-image: none; }
        popover.lumen-main-menu { padding: 5px; border-radius: 10px; }
        popover.lumen-main-menu button { min-height: 28px; padding: 4px 10px; margin: 0; background: transparent; background-image: none; border: none; border-radius: 6px; box-shadow: none; }
        popover.lumen-main-menu button:hover { background-color: alpha(@theme_fg_color, 0.08); }
        popover.lumen-main-menu button:active { background-color: alpha(@theme_fg_color, 0.14); }
        #lumen-find-bar { padding: 6px; border-radius: 8px; border: 1px solid alpha(@theme_fg_color, 0.16); background-color: @theme_bg_color; box-shadow: 0 4px 16px alpha(#000000, 0.22); }
        #lumen-find-bar entry { min-width: 220px; }
        #lumen-find-bar label { padding: 0 4px; color: @theme_fg_color; }
        #lumen-loading-bar { min-height: 3px; padding: 0; background: transparent; box-shadow: none; }
        #lumen-loading-bar trough { min-height: 3px; border: none; border-radius: 0; background: transparent; box-shadow: none; }
        #lumen-loading-bar progress { min-height: 3px; border: none; border-radius: 0; background: @theme_selected_bg_color; box-shadow: none; }
        #lumen-link-preview { padding: 5px 9px; border-radius: 6px; border: 1px solid alpha(@theme_fg_color, 0.15); background: alpha(@theme_bg_color, 0.94); color: @theme_fg_color; font-size: 11px; box-shadow: 0 2px 10px alpha(#000000, 0.18); }
        .lumen-tab { padding: 5px 8px; border-radius: 6px; }
        .lumen-tab.lumen-active-tab { background-color: @theme_selected_bg_color; color: @theme_selected_fg_color; border: 1px solid @theme_selected_bg_color; font-weight: 600; }
        .lumen-tab-close { padding: 4px 7px; color: @theme_fg_color; }
        #private-indicator { color: @warning_color; font-weight: 700; padding: 0 6px; }
        entry:focus { border: 2px solid @theme_selected_bg_color; }
    "#;
    let _ = provider.load_from_data(css.as_bytes());
    if let Some(screen) = gtk::gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
