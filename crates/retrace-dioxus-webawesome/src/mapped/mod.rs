//! The widgets generated from their mappings: each module is generated from the widget
//! mapping of the same name.
//!
//! Generated with the widgets' modules: generate it again, with them, rather than
//! editing it.

mod accordion;
mod accordion_item;
mod animation;
mod badge;
mod button;
mod card;
mod divider;
mod page_layout;
mod qr_code;
mod scroller;
mod skeleton;
mod spinner;

pub use accordion::*;
pub use accordion_item::*;
pub use animation::*;
pub use badge::*;
pub use button::*;
pub use card::*;
pub use divider::*;
pub use page_layout::*;
pub use qr_code::*;
pub use scroller::*;
pub use skeleton::*;
pub use spinner::*;

/// Register every generated widget with `registration`, for all of its styles, and install
/// what each is made of.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    accordion::register(registration);
    accordion_item::register(registration);
    animation::register(registration);
    badge::register(registration);
    button::register(registration);
    card::register(registration);
    divider::register(registration);
    page_layout::register(registration);
    qr_code::register(registration);
    scroller::register(registration);
    skeleton::register(registration);
    spinner::register(registration);
}
