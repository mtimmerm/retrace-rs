//! Level items: the items of [Bulma's level](https://bulma.io/documentation/layout/level/)s.
//!
//! Generated from the widget mapping `level_item.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `level-item`.
pub const CONTAINER_STYLE_LEVEL_ITEM: &str = "level-item";

/// Every style that the widget is registered for.
pub const LEVEL_ITEM_STYLES: [&str; 1] = [CONTAINER_STYLE_LEVEL_ITEM];

/// The property for whether a level item's text is centered: a Boolean.
pub const LEVEL_ITEM_PROP_CENTERED: &str = "centered";

/// Renders a container as an item of a [level](crate::design_system::render_level):
/// a `<div>` with Bulma's `level-item` class, which centers its content: the
/// `level-item` style ([`CONTAINER_STYLE_LEVEL_ITEM`]).  Its text is centered too, as
/// for a heading above a number, while its [`centered`](LEVEL_ITEM_PROP_CENTERED)
/// property is set.  The [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s.
pub fn render_level_item(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("level-item"), if retrace_dioxus::truthy(&element.prop(LEVEL_ITEM_PROP_CENTERED)) { retrace_core::PropValue::from("has-text-centered") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`LEVEL_ITEM_STYLES`], with `registration`, and install
/// what it is made of: `bulma/layout/level.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/layout/level.scss");
    for style in LEVEL_ITEM_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_level_item),
        );
    }
}
