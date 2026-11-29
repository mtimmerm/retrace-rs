//! Levels: [Bulma's level](https://bulma.io/documentation/layout/level/)s.
//!
//! Generated from the widget mapping `level.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `level`.
pub const CONTAINER_STYLE_LEVEL: &str = "level";

/// Every style that the widget is registered for.
pub const LEVEL_STYLES: [&str; 1] = [CONTAINER_STYLE_LEVEL];

/// The property for whether a level stays a row on a narrow screen: a Boolean.
pub const LEVEL_PROP_MOBILE: &str = "mobile";

/// Slot: the level's items, spread out across it, between its left and right items.
pub const LEVEL_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: the items at the level's left end.
pub const LEVEL_SLOT_LEFT: &str = "left";

/// Slot: the items at the level's right end.
pub const LEVEL_SLOT_RIGHT: &str = "right";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const LEVEL_SLOTS: [&str; 2] = [LEVEL_SLOT_LEFT, LEVEL_SLOT_RIGHT];

/// Renders a container as Bulma's `level`: a row of items, vertically centered, with
/// the items of its [left](LEVEL_SLOT_LEFT) and [right](LEVEL_SLOT_RIGHT) slots at
/// either end, and those of its main slot spread out between them: the `level` style
/// ([`CONTAINER_STYLE_LEVEL`]).  Its items are usually
/// [level items](crate::design_system::render_level_item).  On a narrow screen, the
/// items are stacked, unless the [`mobile`](LEVEL_PROP_MOBILE) property is set.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the level's.
pub fn render_level(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        nav {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("level"), if retrace_dioxus::truthy(&element.prop(LEVEL_PROP_MOBILE)) { retrace_core::PropValue::from("is-mobile") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(LEVEL_SLOT_LEFT).is_empty() {
                div {
                    "class": "level-left",
                    {element.slot(LEVEL_SLOT_LEFT).render()}
                }
            }
            {element.slot(LEVEL_SLOT_MAIN).render()}
            if !element.slot(LEVEL_SLOT_RIGHT).is_empty() {
                div {
                    "class": "level-right",
                    {element.slot(LEVEL_SLOT_RIGHT).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`LEVEL_STYLES`], with `registration`, and install
/// what it is made of: `bulma/layout/level.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/layout/level.scss");
    for style in LEVEL_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_level));
    }
}
