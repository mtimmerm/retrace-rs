//! Dialogs: [`<wa-dialog>`](https://webawesome.com/docs/components/dialog).
//!
//! Generated from the widget mapping `dialog.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `expander` style `dialog`.
pub const EXPANDER_STYLE_DIALOG: &str = "dialog";

/// Every style that the widget is registered for.
pub const DIALOG_STYLES: [&str; 1] = [EXPANDER_STYLE_DIALOG];

/// The property `expanded` of a `expander` widget.
pub const DIALOG_PROP_EXPANDED: &str = retrace_core::PROP_EXPANDED;

/// Renders an expander as a `<wa-dialog>`: a modal window over the app, which shows the expander's content
/// while it is expanded: the `dialog` style ([`EXPANDER_STYLE_DIALOG`]).
///
/// The dialog is only rendered while its element's
/// [`expanded`](retrace_core::PROP_EXPANDED) property is `true`: nothing at all is
/// rendered while it is collapsed.  Its main slot is the content, and its label and
/// description slots aren't shown: the dialog has no header.
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `wa-dialog`'s.
///
/// The dialog is only opened and closed by the application, by expanding and
/// collapsing it.  The user can't close it: the crate's script cancels the requests to
/// close it that `<wa-dialog>` makes when the user presses Escape, say, and the dialog
/// shakes instead.
pub fn render_dialog(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        if retrace_dioxus::truthy(&element.prop(DIALOG_PROP_EXPANDED)) {
            wa-dialog {
                "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
                "open": true,
                "without-header": "",
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`DIALOG_STYLES`], with `registration`, and install
/// what it is made of: `dialog`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "dialog");
    for style in DIALOG_STYLES {
        registration.register(retrace_core::IFACE_EXPANDER, style, Arc::new(render_dialog));
    }
}
