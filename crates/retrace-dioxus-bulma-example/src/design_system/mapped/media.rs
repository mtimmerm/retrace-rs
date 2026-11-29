//! Media objects: [Bulma's media object](https://bulma.io/documentation/layout/media-object/)s.
//!
//! Generated from the widget mapping `media.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `media`.
pub const CONTAINER_STYLE_MEDIA: &str = "media";

/// Every style that the widget is registered for.
pub const MEDIA_STYLES: [&str; 1] = [CONTAINER_STYLE_MEDIA];

/// Slot: the media object's content.
pub const MEDIA_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: the media at its left, like a picture.
pub const MEDIA_SLOT_LEFT: &str = "left";

/// Slot: what is at its right, like a delete button.
pub const MEDIA_SLOT_RIGHT: &str = "right";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const MEDIA_SLOTS: [&str; 2] = [MEDIA_SLOT_LEFT, MEDIA_SLOT_RIGHT];

/// Renders a container as Bulma's `media` object: content beside media, like a comment
/// beside its author's picture, or a post with its actions: the `media` style
/// ([`CONTAINER_STYLE_MEDIA`]).  Its [left](MEDIA_SLOT_LEFT) slot is at its left, its
/// [right](MEDIA_SLOT_RIGHT) slot at its right, and its main slot, the content, between
/// them, taking the space that is left.  The [`class`](retrace_dioxus::PROP_CLASS) is
/// the `<article>`'s.
pub fn render_media(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        article {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("media"), element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(MEDIA_SLOT_LEFT).is_empty() {
                figure {
                    "class": "media-left",
                    {element.slot(MEDIA_SLOT_LEFT).render()}
                }
            }
            div {
                "class": "media-content",
                {element.slot(MEDIA_SLOT_MAIN).render()}
            }
            if !element.slot(MEDIA_SLOT_RIGHT).is_empty() {
                div {
                    "class": "media-right",
                    {element.slot(MEDIA_SLOT_RIGHT).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`MEDIA_STYLES`], with `registration`, and install
/// what it is made of: `bulma/layout/media.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/layout/media.scss");
    for style in MEDIA_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_media));
    }
}
