//! Breadcrumbs: [Bulma's breadcrumb](https://bulma.io/documentation/components/breadcrumb/)s.
//!
//! Generated from the widget mapping `breadcrumb.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `button+` style `breadcrumb`.
pub const BUTTON_GROUP_STYLE_BREADCRUMB: &str = "breadcrumb";

/// Every style that the widget is registered for.
pub const BREADCRUMB_STYLES: [&str; 1] = [BUTTON_GROUP_STYLE_BREADCRUMB];

/// The property for what separates a breadcrumb's levels: a slash, by default, or
/// Bulma's `arrow`, `bullet`, `dot`, or `succeeds`.
pub const BREADCRUMB_PROP_SEPARATOR: &str = "separator";

/// The property for where a breadcrumb is: `left` (the default), `centered`, or `right`.
pub const BREADCRUMB_PROP_ALIGNMENT: &str = "alignment";

/// The property for a breadcrumb's size: `small`, `normal` (the default), `medium`,
/// or `large`.
pub const BREADCRUMB_PROP_SIZE: &str = "size";

/// Renders a button group as Bulma's `breadcrumb`: the trail of levels down to where
/// the user is, each a [link](crate::design_system::render_breadcrumb_item), a button in
/// the same style, separated by slashes: the `breadcrumb` style
/// ([`BUTTON_GROUP_STYLE_BREADCRUMB`]).
///
/// The element's label slot's text is the trail's `aria-label`, which assistive
/// technologies read as what it is ("breadcrumbs", if it is empty); its icon and
/// description slots aren't shown.  The [`BREADCRUMB_PROP_SEPARATOR`],
/// [`BREADCRUMB_PROP_ALIGNMENT`], and [`BREADCRUMB_PROP_SIZE`] properties are Bulma's
/// classes for them, and the [`class`](retrace_dioxus::PROP_CLASS) is the `<nav>`'s.
pub fn render_breadcrumb(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        nav {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("breadcrumb"), if retrace_dioxus::truthy(&element.prop(BREADCRUMB_PROP_SEPARATOR)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("has-"), element.prop(BREADCRUMB_PROP_SEPARATOR), retrace_core::PropValue::from("-separator")]) } else { retrace_core::PropValue::Null }, match retrace_dioxus::text_of(&element.prop(BREADCRUMB_PROP_ALIGNMENT)).as_deref() { Some("centered") => retrace_core::PropValue::from("is-centered"), Some("right") => retrace_core::PropValue::from("is-right"), _ => retrace_core::PropValue::Null }, match retrace_dioxus::text_of(&element.prop(BREADCRUMB_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            "aria-label": retrace_dioxus::attribute(retrace_dioxus::first_truthy([retrace_dioxus::slot_value(&element, retrace_core::SLOT_LABEL), retrace_core::PropValue::from("breadcrumbs")])),
            ul {
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`BREADCRUMB_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/breadcrumb.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/breadcrumb.scss");
    for style in BREADCRUMB_STYLES {
        registration.register(
            retrace_core::IFACE_BUTTON_GROUP,
            style,
            Arc::new(render_breadcrumb),
        );
    }
}
