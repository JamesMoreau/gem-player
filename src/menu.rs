use std::sync::{
    Arc,
    mpsc::{Receiver, channel},
};

use fully_pub::fully_pub;
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

use crate::commands::GemCommand;

#[fully_pub]
struct MenuBar {
    menu: Menu,
    menu_receiver: Receiver<MenuEvent>,
}

// Create a native macOS menu using the Muda crate. Custom menu items use
// GemCommand as their ID, allowing menu events to be forwarded directly
// into the application's command system.
pub fn create_menu() -> (Menu, Receiver<MenuEvent>) {
    let (sender, receiver) = channel();

    MenuEvent::set_event_handler(Some(Arc::new(move |event| {
        let _ = sender.send(event);
    })));

    let menu = Menu::with_items(&[
        #[cfg(target_os = "macos")]
        &Submenu::with_items(
            t!("app"),
            true,
            &[
                &PredefinedMenuItem::about(Some(&t!("about")), None),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::services(Some(&t!("services"))),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::hide(Some(&t!("hide", app = t!("app")))),
                &PredefinedMenuItem::hide_others(Some(&t!("hide_others"))),
                &PredefinedMenuItem::show_all(Some(&t!("show_all"))),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::quit(Some(&t!("quit"))),
            ],
        )
        .unwrap(),
        &Submenu::with_items(t!("file"), true, &[&PredefinedMenuItem::close_window(Some(&t!("close_window")))]).unwrap(),
        &Submenu::with_items(
            t!("window"),
            true,
            &[
                &PredefinedMenuItem::minimize(Some(&t!("minimize"))),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::fullscreen(Some(&t!("fullscreen"))),
            ],
        )
        .unwrap(),
        &Submenu::with_items(
            t!("help"),
            true,
            &[&MenuItem::with_id(GemCommand::ReportIssue, t!("report_issue"), true, None)],
        )
        .unwrap(),
    ])
    .unwrap();

    (menu, receiver)
}

#[cfg(target_os = "macos")]
pub fn remove_menu(menu: &Menu) {
    menu.remove_for_nsapp();
}

#[cfg(target_os = "macos")]
pub fn init_menu(menu: &Menu) {
    menu.init_for_nsapp();
}
