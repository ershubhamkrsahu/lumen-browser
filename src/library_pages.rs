use super::{open_page_panel, Browser};
use std::{cell::RefCell, rc::Rc};

pub(super) fn show_bookmarks(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "bookmarks".into();
    open_page_panel(browser);
}

pub(super) fn show_history(browser: &Rc<RefCell<Browser>>) {
    browser.borrow_mut().panel_page = "history".into();
    open_page_panel(browser);
}
