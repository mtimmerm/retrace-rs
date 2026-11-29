//! Menu items: the items of [Bulma's menu](https://bulma.io/documentation/components/menu/)s.
//!
//! Generated from the widget mapping `menu_item.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `button` style `menu`.
pub const BUTTON_STYLE_MENU: &str = "menu";

/// Every style that the widget is registered for.
pub const MENU_ITEM_STYLES: [&str; 1] = [BUTTON_STYLE_MENU];

/// The property for whether a menu item is the active one: a Boolean.
pub const MENU_ITEM_PROP_ACTIVE: &str = "active";

/// Renders a button as an item of a [menu list](crate::design_system::render_menu_list):
/// a [link button](crate::design_system::render_link_button), an `<a>` that acts as a
/// button, in a list item, as Bulma's menus have: the `menu` style
/// ([`BUTTON_STYLE_MENU`]).
///
/// The item shows its icon slot, and then its label slot; its badge and description
/// slots aren't shown.  The item is highlighted while its
/// [`active`](MENU_ITEM_PROP_ACTIVE) property is set, as the menu's item for the page
/// that is shown, say.  The [`class`](retrace_dioxus::PROP_CLASS) is the `<a>`'s.
///
/// Like a link button, a click, or Space while it has the focus, reports a click,
/// rather than going anywhere.  The item is disabled when its element isn't enabled, or
/// when the application doesn't listen for its clicks: it then has no `href`, is
/// `aria-disabled`, can't take the focus, and ignores clicks.  It reports the focus
/// coming and going when the application listens for them, and takes the focus when the
/// application asks it to.
pub fn render_menu_item(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true)
        && element.listens_for(retrace_core::INPUT_CLICK);
    let on_click_when = enabled;
    let on_keydown_when = enabled;
    let on_click = element.clone();
    let on_keydown = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        li {
            a {
                "data-retrace-id": "{element.id()}",
                "role": "button",
                "href": retrace_dioxus::attribute(if enabled { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
                "aria-disabled": retrace_dioxus::attribute(if !enabled { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                "aria-current": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(MENU_ITEM_PROP_ACTIVE)) { retrace_core::PropValue::from("page") } else { retrace_core::PropValue::Null }),
                "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[if retrace_dioxus::truthy(&element.prop(MENU_ITEM_PROP_ACTIVE)) { retrace_core::PropValue::from("is-active") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
                onclick: move |event: MouseEvent| {
                    event.prevent_default();
                    if on_click_when && on_click.listens_for(retrace_core::INPUT_CLICK) {
                        event.stop_propagation();
                        on_click.send_event(retrace_core::INPUT_CLICK);
                    }
                },
                onkeydown: move |event: KeyboardEvent| {
                    if event.key().to_string() != " " {
                        return;
                    }
                    event.prevent_default();
                    if on_keydown_when && on_keydown.listens_for(retrace_core::INPUT_CLICK) {
                        event.stop_propagation();
                        on_keydown.send_event(retrace_core::INPUT_CLICK);
                    }
                },
                onfocus: move |_: FocusEvent| {
                    if on_focus.listens_for(retrace_core::INPUT_FOCUS) {
                        on_focus.send_event(retrace_core::INPUT_FOCUS);
                    }
                },
                onblur: move |_: FocusEvent| {
                    if on_blur.listens_for(retrace_core::INPUT_BLUR) {
                        on_blur.send_event(retrace_core::INPUT_BLUR);
                    }
                },
                if !element.slot(retrace_core::SLOT_ICON).is_empty() {
                    span {
                        "class": "icon",
                        {element.slot(retrace_core::SLOT_ICON).render()}
                    }
                }
                {element.slot(retrace_core::SLOT_LABEL).render()}
            }
        }
    }
}

/// Register the widget for each style in [`MENU_ITEM_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/menu.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/menu.scss");
    for style in MENU_ITEM_STYLES {
        registration.register(
            retrace_core::IFACE_BUTTON,
            style,
            Arc::new(render_menu_item),
        );
    }
}
