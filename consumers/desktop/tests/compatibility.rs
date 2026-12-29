//! Generic downstream code that compiled against 0.1.0-beta.6.
use iced::{Renderer, advanced::Widget};
use iced_m3::{Element, Menu, MenuItem, Theme, expressive, menu};

#[test]
fn menus_do_not_require_unpin_or_static_messages() {
    // A wrapper can move a menu freely even when the application's messages
    // are pinned. Its Widget implementation also accepts borrowed messages.
    fn check<Message: Clone>() {
        fn widget<M, W: Widget<M, Theme, Renderer> + Unpin>() {}
        widget::<Message, Menu<'static, Message>>();
    }
    check::<std::marker::PhantomPinned>();

    let action = String::from("Copy");
    let menu = menu("Actions", [MenuItem::new("Copy", action.as_str())]);
    let _: Element<'_, &str> = menu.into();
}

#[test]
fn custom_toolbar_keeps_both_public_paths_and_accepts_non_clone_messages() {
    struct Message;
    let bar: expressive::Toolbar<'_, Message> = iced_m3::toolbar([]);
    let bar: iced_m3::Toolbar<'_, Message> = bar.vertical(true).floating(true);
    let _: Element<'_, Message> = bar.into();
}
