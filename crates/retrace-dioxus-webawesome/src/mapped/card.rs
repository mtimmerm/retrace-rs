//! Cards: [`<wa-card>`](https://webawesome.com/docs/components/card).
//!
//! Generated from the widget mapping `card.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `card`.
pub const CONTAINER_STYLE_CARD: &str = "card";

/// Every style that the widget is registered for.
pub const CARD_STYLES: [&str; 1] = [CONTAINER_STYLE_CARD];

/// The property for a card's appearance: one of Web Awesome's, `accent`, `filled`,
/// `outlined` (the default), `filled-outlined`, or `plain`.
pub const CARD_PROP_APPEARANCE: &str = "appearance";

/// The property for a card's orientation: `vertical` (the default), with its media
/// above its content, or `horizontal`, with its media beside it and its actions at
/// the end.
pub const CARD_PROP_ORIENTATION: &str = "orientation";

/// Slot: the card's main content, `<wa-card>`'s default slot.
pub const CARD_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: media, like an image, shown at the start of the card.
pub const CARD_SLOT_MEDIA: &str = "media";

/// Slot: the card's header.
pub const CARD_SLOT_HEADER: &str = "header";

/// Slot: actions shown in the header of a vertical card.
pub const CARD_SLOT_HEADER_ACTIONS: &str = "header-actions";

/// Slot: the card's footer.
pub const CARD_SLOT_FOOTER: &str = "footer";

/// Slot: actions shown in the footer of a vertical card.
pub const CARD_SLOT_FOOTER_ACTIONS: &str = "footer-actions";

/// Slot: actions shown at the end of a horizontal card.
pub const CARD_SLOT_ACTIONS: &str = "actions";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const CARD_SLOTS: [&str; 6] = [
    CARD_SLOT_MEDIA,
    CARD_SLOT_HEADER,
    CARD_SLOT_HEADER_ACTIONS,
    CARD_SLOT_FOOTER,
    CARD_SLOT_FOOTER_ACTIONS,
    CARD_SLOT_ACTIONS,
];

/// Renders a card as a `<wa-card>`: related content and actions, grouped in a bordered
/// container, like a product, an article, or a user's profile.
///
/// The element's main slot is the card's main content, and each of its other slots,
/// named for `<wa-card>`'s slots, is that slot: see [`CARD_SLOTS`].  A slot is only
/// filled when it has content.  The [`CARD_PROP_APPEARANCE`] and
/// [`CARD_PROP_ORIENTATION`] properties are passed on when they are set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-card`'s.
pub fn render_card(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-card {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "appearance": retrace_dioxus::attribute(element.prop(CARD_PROP_APPEARANCE)),
            "orientation": retrace_dioxus::attribute(element.prop(CARD_PROP_ORIENTATION)),
            if !element.slot(CARD_SLOT_MEDIA).is_empty() {
                div {
                    "slot": "media",
                    {element.slot(CARD_SLOT_MEDIA).render()}
                }
            }
            if !element.slot(CARD_SLOT_HEADER).is_empty() {
                div {
                    "slot": "header",
                    {element.slot(CARD_SLOT_HEADER).render()}
                }
            }
            if !element.slot(CARD_SLOT_HEADER_ACTIONS).is_empty() {
                div {
                    "slot": "header-actions",
                    {element.slot(CARD_SLOT_HEADER_ACTIONS).render()}
                }
            }
            if !element.slot(CARD_SLOT_FOOTER).is_empty() {
                div {
                    "slot": "footer",
                    {element.slot(CARD_SLOT_FOOTER).render()}
                }
            }
            if !element.slot(CARD_SLOT_FOOTER_ACTIONS).is_empty() {
                div {
                    "slot": "footer-actions",
                    {element.slot(CARD_SLOT_FOOTER_ACTIONS).render()}
                }
            }
            if !element.slot(CARD_SLOT_ACTIONS).is_empty() {
                div {
                    "slot": "actions",
                    {element.slot(CARD_SLOT_ACTIONS).render()}
                }
            }
            {element.slot(CARD_SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`CARD_STYLES`], with `registration`, and install
/// what it is made of: `card`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "card");
    for style in CARD_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_card));
    }
}
