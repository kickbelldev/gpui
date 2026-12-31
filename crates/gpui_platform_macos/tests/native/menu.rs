use crate::test;
use dispatch2::DispatchQueue;
use gpui::{AsyncApp, Menu, MenuItem, MenuRole};
use gpui_util::defer;
use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{NSApplication, NSMenu};
use objc2_foundation::ns_string;

fn restore_menus(cx: &AsyncApp) -> impl Drop + '_ {
    let previous = cx.update(|cx| cx.get_menus().unwrap_or_default());
    defer(|| cx.update(|cx| cx.set_menus(previous)))
}

fn submenu(menu: &NSMenu, index: isize) -> Retained<NSMenu> {
    menu.itemAtIndex(index).unwrap().submenu().unwrap()
}

// AppKit can still report the previous system menus until control returns
// to the main queue. GPUI can poll multiple foreground tasks in one turn.
async fn wait_for_main_queue() {
    let (send, received) = futures::channel::oneshot::channel();
    DispatchQueue::main().exec_async(move || {
        let _ = send.send(());
    });
    received.await.unwrap();
}

#[test]
async fn window_menu_fallback(cx: &mut AsyncApp) {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    let _restore = restore_menus(cx);

    cx.update(|cx| cx.set_menus([Menu::new("App"), Menu::new("Window")]));
    // AppKit can still return a detached Window menu while it is retained, so
    // don't hold on to this one.
    assert!(std::ptr::eq(
        &*app.windowsMenu().unwrap(),
        &*submenu(&app.mainMenu().unwrap(), 1)
    ));

    cx.update(|cx| cx.set_menus([Menu::new("App"), Menu::new("창")]));
    wait_for_main_queue().await;
    assert!(app.windowsMenu().is_none());
}

#[test]
async fn disabled_top_level_menu(cx: &mut AsyncApp) {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    let _restore = restore_menus(cx);

    cx.update(|cx| {
        cx.set_menus([
            Menu::new("App"),
            Menu::new("Edit")
                .disabled(true)
                .items([MenuItem::action("Custom", gpui::NoAction)]),
        ])
    });
    let bar = app.mainMenu().unwrap();
    // Were automatic enabling on, AppKit would apply it here.
    bar.update();
    assert!(bar.itemAtIndex(0).unwrap().isEnabled());
    assert!(!bar.itemAtIndex(1).unwrap().isEnabled());
}

#[test]
async fn localized_window_menu_takes_precedence(cx: &mut AsyncApp) {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    let _restore = restore_menus(cx);

    cx.update(|cx| {
        cx.set_menus([
            Menu::new("App"),
            Menu::new("Window"),
            Menu::new("창")
                .role(MenuRole::Window)
                .items([MenuItem::action("Custom", gpui::NoAction)]),
            Menu::new("Other").role(MenuRole::Window),
        ])
    });
    let bar = app.mainMenu().unwrap();
    let window = submenu(&bar, 2);
    assert!(std::ptr::eq(&*app.windowsMenu().unwrap(), &*window));
    assert!(window.itemWithTitle(ns_string!("Custom")).is_some());
}

#[test]
#[expect(
    deprecated,
    reason = "Exercise both Services APIs during the transition"
)]
async fn services_menu_uses_the_first_submenu(cx: &mut AsyncApp) {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    let _restore = restore_menus(cx);

    let services = MenuItem::submenu(Menu::new("서비스").role(MenuRole::Services));
    let legacy = MenuItem::os_submenu("Services", gpui::SystemMenuType::Services);
    for items in [[services.clone(), legacy.clone()], [legacy, services]] {
        cx.update(|cx| cx.set_menus([Menu::new("App").items(items)]));
        wait_for_main_queue().await;
        let app_menu = submenu(&app.mainMenu().unwrap(), 0);
        assert!(std::ptr::eq(
            &*app.servicesMenu().unwrap(),
            &*submenu(&app_menu, 0)
        ));
    }
    cx.update(|cx| cx.set_menus([Menu::new("App")]));
    wait_for_main_queue().await;
    assert!(app.servicesMenu().is_none());
}
