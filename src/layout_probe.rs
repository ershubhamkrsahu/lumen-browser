//! Opt-in installed-app geometry instrumentation. Never enabled in normal profiles.
use super::*;
pub(super) fn install(
    browser: &Rc<RefCell<Browser>>,
    root: &gtk::Box,
    shell_views: &Rc<RefCell<Vec<WebView>>>,
) {
    if let Some(path) = std::env::var_os("LUMEN_LAYOUT_PROBE") {
        let path = PathBuf::from(path);
        let top = root.toplevel().unwrap();
        let app = Rc::downgrade(browser);
        let views = Rc::clone(shell_views);
        let mut last_command = String::new();
        gtk::glib::timeout_add_local(Duration::from_millis(16), move || {
            let Some(app) = app.upgrade() else {
                return gtk::glib::ControlFlow::Break;
            };
            if let Ok(command) = std::fs::read_to_string(path.with_extension("command")) {
                if command != last_command {
                    last_command = command.clone();
                    if command == "stress-header" || command == "reset-header" {
                        if let Some(view) = views.borrow().first() {
                            view.webview().set_size_request(
                                -1,
                                if command == "stress-header" { 700 } else { -1 },
                            );
                        }
                    }
                    if command.starts_with("focus-settings") {
                        if let Some(view) = views.borrow().get(2) {
                            let _ = view.focus();
                            let _ = view.evaluate_script("let el=document.querySelector('.settings-page');if(el){el.tabIndex=-1;el.focus();}");
                        }
                    }
                    if let Ok(command) = serde_json::from_str::<bridge::BrowserCommand>(&command) {
                        apply_shell_command(&app, command);
                        notify_shell(&app);
                    }
                }
            }
            fn walk(
                w: &gtk::Widget,
                top: &gtk::Widget,
                out: &mut Vec<serde_json::Value>,
                parent: usize,
            ) {
                let id = out.len();
                let (x, y) = w.translate_coordinates(top, 0, 0).unwrap_or((0, 0));
                out.push(serde_json::json!({"id":id,"parent":parent,"type":w.type_().name(),"name":w.widget_name().to_string(),"x":x,"y":y,"width":w.allocated_width(),"height":w.allocated_height(),"visible":w.is_visible(),"request":w.size_request()}));
                if let Ok(c) = w.clone().downcast::<gtk::Container>() {
                    for child in c.children() {
                        walk(&child, top, out, id);
                    }
                }
            }
            let mut bounds = Vec::new();
            walk(&top, &top, &mut bounds, 0);
            let temp = path.with_extension("tmp");
            let _ = std::fs::write(&temp, serde_json::to_vec_pretty(&bounds).unwrap());
            let _ = std::fs::rename(temp, &path);
            for (i, view) in views.borrow().iter().enumerate() {
                let output = path.with_extension(format!("dom{i}"));
                let _ = view.evaluate_script_with_callback("JSON.stringify({scrollTop:document.querySelector('.settings-page')?.scrollTop,scrollHeight:document.querySelector('.settings-page')?.scrollHeight,clientHeight:document.querySelector('.settings-page')?.clientHeight,focused:document.activeElement?.className,viewport:[innerWidth,innerHeight],root:(()=>{let r=document.querySelector('#root > *')?.getBoundingClientRect();return r?{x:r.x,y:r.y,width:r.width,height:r.height}:null})(),address:document.querySelector('input[aria-label=\"Address and search\"]')?.value})",move |value| {let _=std::fs::write(&output,serde_json::from_str::<String>(&value).unwrap_or(value));});
            }
            gtk::glib::ControlFlow::Continue
        });
    }
}
