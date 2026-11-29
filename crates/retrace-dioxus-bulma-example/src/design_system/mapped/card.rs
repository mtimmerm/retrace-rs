//! Cards: [Bulma's card](https://bulma.io/documentation/components/card/)s.
//!
//! Generated from the widget mapping `card.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `card`.
pub const CONTAINER_STYLE_CARD: &str = "card";

/// Every style that the widget is registered for.
pub const CARD_STYLES: [&str; 1] = [CONTAINER_STYLE_CARD];

/// Slot: the card's main content.
pub const CARD_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: the card's header: its title.
pub const CARD_SLOT_HEADER: &str = "header";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const CARD_SLOTS: [&str; 1] = [CARD_SLOT_HEADER];

/// Renders a container as Bulma's card: related content in a bordered box, with a
/// header above it: the `card` style ([`CONTAINER_STYLE_CARD`]).  The header isn't
/// shown when it has no content.  The [`class`](retrace_dioxus::PROP_CLASS) is the
/// card's.
pub fn render_card(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("card"), element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(CARD_SLOT_HEADER).is_empty() {
                header {
                    "class": "card-header",
                    p {
                        "class": "card-header-title",
                        {element.slot(CARD_SLOT_HEADER).render()}
                    }
                }
            }
            div {
                "class": "card-content",
                {element.slot(CARD_SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`CARD_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/card.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/card.scss");
    for style in CARD_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_card));
    }
}
