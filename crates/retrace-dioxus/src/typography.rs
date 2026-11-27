//! The typographic containers: HTML's elements for text, like paragraphs, headings,
//! emphasis, and links, each wrapping the content of its main slot; and the link
//! button, an `<a>` that acts as a button.
//!
//! See the crate documentation for an overview.

use dioxus::prelude::*;
use retrace_core::{
    INPUT_BLUR, INPUT_CLICK, INPUT_FOCUS, PROP_ENABLED, SLOT_BADGE, SLOT_ICON, SLOT_LABEL,
    SLOT_MAIN,
};

use crate::attributes::text_attribute;
use crate::element::ElementRef;
use crate::focus::take_focus_on_request;

/// The property for CSS declarations of an element's HTML element, like an HTML `style`
/// attribute: `color: red; margin: 0`, say.  The typographic containers put it on the
/// HTML element they render.
pub const PROP_STYLE: &str = "style";

/// The property for the URL that a link goes to, its `href`.
pub const PROP_HREF: &str = "href";

/// The style of the typographic container that is a link, an `<a>`, with its
/// [`href`](PROP_HREF).
pub const CONTAINER_STYLE_LINK: &str = "link";

/// The style of the [`button`](retrace_core::IFACE_BUTTON) that is a link, an `<a>` that acts
/// as a button: see [`render_link_button`].
pub const BUTTON_STYLE_LINK: &str = "link";

/// Defines the renderer of the typographic containers, and [`TYPOGRAPHY_STYLES`].
macro_rules! typography {
    ($($style:literal => $tag:ident,)*) => {
        /// The styles of the typographic containers that wrap their content in an HTML
        /// element, each with the element's tag: `para` is a `<p>`, `b` a `<strong>`,
        /// `i` an `<em>`, and the rest have their elements' names.  The
        /// [link](CONTAINER_STYLE_LINK) is one too.
        pub const TYPOGRAPHY_STYLES: &[(&str, &str)] = &[$(($style, stringify!($tag))),*];

        /// Renders a typographic container: the content of its main slot in the HTML
        /// element of its style (see [`TYPOGRAPHY_STYLES`]), with its
        /// [`class`](crate::PROP_CLASS) and [`style`](PROP_STYLE).
        pub fn render_typography(
            _iface: &str,
            style: &str,
            element: ReadSignal<ElementRef>,
        ) -> Element {
            let element = element();
            let class = Some(element.classes("")).filter(|class| !class.is_empty());
            let css = text_attribute(&element, PROP_STYLE);
            let content = element.slot(SLOT_MAIN).render();
            match style {
                $($style => rsx! { $tag { class, style: css, {content} } },)*
                _ => VNode::empty(),
            }
        }
    };
}

typography! {
    "para" => p,
    "h1" => h1,
    "h2" => h2,
    "h3" => h3,
    "h4" => h4,
    "h5" => h5,
    "h6" => h6,
    "b" => strong,
    "i" => em,
    "blockquote" => blockquote,
    "q" => q,
    "cite" => cite,
    "code" => code,
    "small" => small,
    "span" => span,
    "div" => div,
    "mark" => mark,
    "sub" => sub,
    "sup" => sup,
}

/// Renders a link: the content of its main slot in an `<a>` that goes to its
/// [`href`](PROP_HREF), with its [`class`](crate::PROP_CLASS) and
/// [`style`](PROP_STYLE).
pub fn render_link(_iface: &str, _style: &str, element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    let class = Some(element.classes("")).filter(|class| !class.is_empty());
    rsx! {
        a {
            class,
            style: text_attribute(&element, PROP_STYLE),
            href: text_attribute(&element, PROP_HREF),
            {element.slot(SLOT_MAIN).render()}
        }
    }
}

/// Renders a button that is a link: an `<a>` that acts as a button
/// (`role="button"`), showing its icon, label, and badge slots, in that order, with
/// its [`class`](crate::PROP_CLASS) and [`style`](PROP_STYLE).  A click, or Enter or
/// Space while it has the focus, reports [`INPUT_CLICK`](retrace_core::INPUT_CLICK), rather
/// than going anywhere.  Its `href` is an inert `#`, which makes it look and behave
/// like a link (with the pointer cursor, taking the focus, and clicked by Enter), but
/// the click doesn't follow it.
///
/// Like any button, it is disabled when its element isn't enabled, or when the
/// application doesn't listen for its clicks: it then has no `href`, is
/// `aria-disabled`, can't take the focus, and ignores clicks.  It reports the focus coming and going when the
/// application listens for them, and takes the focus when the application asks it to.
pub fn render_link_button(_iface: &str, _style: &str, element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    take_focus_on_request(&element);
    let enabled =
        element.prop(PROP_ENABLED).as_bool().unwrap_or(true) && element.listens_for(INPUT_CLICK);
    let class = Some(element.classes("")).filter(|class| !class.is_empty());
    let (clicks, keys, focuses, blurs) = (
        element.clone(),
        element.clone(),
        element.clone(),
        element.clone(),
    );
    rsx! {
        a {
            "data-retrace-id": "{element.id()}",
            class,
            style: text_attribute(&element, PROP_STYLE),
            role: "button",
            href: enabled.then_some("#"),
            "aria-disabled": (!enabled).then_some("true"),
            onclick: move |event: MouseEvent| {
                event.prevent_default();
                if enabled {
                    event.stop_propagation();
                    clicks.send_event(INPUT_CLICK);
                }
            },
            // A link is clicked by Enter, but not by Space, as a button is.
            onkeydown: move |event: KeyboardEvent| {
                let space = matches!(event.key(), Key::Character(c) if c == " ");
                if enabled && space {
                    event.prevent_default();
                    event.stop_propagation();
                    keys.send_event(INPUT_CLICK);
                }
            },
            onfocus: move |_| {
                if focuses.listens_for(INPUT_FOCUS) {
                    focuses.send_event(INPUT_FOCUS);
                }
            },
            onblur: move |_| {
                if blurs.listens_for(INPUT_BLUR) {
                    blurs.send_event(INPUT_BLUR);
                }
            },
            {element.slot(SLOT_ICON).render()}
            {element.slot(SLOT_LABEL).render()}
            {element.slot(SLOT_BADGE).render()}
        }
    }
}
