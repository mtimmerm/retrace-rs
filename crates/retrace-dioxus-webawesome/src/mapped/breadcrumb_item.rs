//! Breadcrumb items: [`<wa-breadcrumb-item>`](https://webawesome.com/docs/components/breadcrumb-item)s.
//!
//! Generated from the widget mapping `breadcrumb_item.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `button` style `breadcrumb`.
pub const BUTTON_STYLE_BREADCRUMB: &str = "breadcrumb";

/// Every style that the widget is registered for.
pub const BREADCRUMB_ITEM_STYLES: [&str; 1] = [BUTTON_STYLE_BREADCRUMB];

/// Renders a button as a `<wa-breadcrumb-item>`, in a [breadcrumb](crate::render_breadcrumb):
/// a level of the trail, which the user clicks to go back to it: the `breadcrumb` style
/// ([`BUTTON_STYLE_BREADCRUMB`]).
///
/// The element's icon slot is before the label (the item's `start` slot), its label slot
/// is the item's label, and its badge slot is after it (the `end` slot).  Its description
/// slot isn't shown.  The [`class`](retrace_dioxus::PROP_CLASS) is the
/// `wa-breadcrumb-item`'s.
///
/// The item reports clicks when the application listens for them, and it is enabled.  A
/// disabled item, when its element isn't enabled, or the application doesn't listen for
/// its clicks, is `aria-disabled`, and ignores clicks.  The item doesn't take the focus
/// when the application asks it to: `<wa-breadcrumb-item>` doesn't pass the focus on to
/// the button inside it.
pub fn render_breadcrumb_item(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true)
        && element.listens_for(retrace_core::INPUT_CLICK);
    let on_click_when = enabled;
    let on_click = element.clone();
    rsx! {
        wa-breadcrumb-item {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "aria-disabled": retrace_dioxus::attribute(if !enabled { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
            onclick: move |event: MouseEvent| {
                if on_click_when && on_click.listens_for(retrace_core::INPUT_CLICK) {
                    event.stop_propagation();
                    on_click.send_event(retrace_core::INPUT_CLICK);
                }
            },
            if !element.slot(retrace_core::SLOT_ICON).is_empty() {
                span {
                    "slot": "start",
                    {element.slot(retrace_core::SLOT_ICON).render()}
                }
            }
            {element.slot(retrace_core::SLOT_LABEL).render()}
            if !element.slot(retrace_core::SLOT_BADGE).is_empty() {
                span {
                    "slot": "end",
                    {element.slot(retrace_core::SLOT_BADGE).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`BREADCRUMB_ITEM_STYLES`], with `registration`, and install
/// what it is made of: `breadcrumb-item`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "breadcrumb-item");
    for style in BREADCRUMB_ITEM_STYLES {
        registration.register(
            retrace_core::IFACE_BUTTON,
            style,
            Arc::new(render_breadcrumb_item),
        );
    }
}
