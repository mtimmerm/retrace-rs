//! The widgets generated from their mappings: each module is generated from the widget
//! mapping of the same name.
//!
//! Generated with the widgets' modules: generate it again, with them, rather than
//! editing it.

mod button;
mod page_layout;

pub use button::*;
pub use page_layout::*;

/// Register every generated widget with `registration`, for all of its styles, and install
/// what each is made of.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    button::register(registration);
    page_layout::register(registration);
}
