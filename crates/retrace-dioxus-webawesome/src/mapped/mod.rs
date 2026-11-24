//! The widgets generated from their mappings: each module is generated from the widget
//! mapping of the same name.
//!
//! Generated with the widgets' modules: generate it again, with them, rather than
//! editing it.

mod animation;
mod badge;
mod button;
mod card;
mod page_layout;
mod scroller;

pub use animation::*;
pub use badge::*;
pub use button::*;
pub use card::*;
pub use page_layout::*;
pub use scroller::*;

/// Register every generated widget with `registration`, for all of its styles, and install
/// what each is made of.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    animation::register(registration);
    badge::register(registration);
    button::register(registration);
    card::register(registration);
    page_layout::register(registration);
    scroller::register(registration);
}
