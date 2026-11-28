//! The widgets generated from their mappings: each module is generated from the widget
//! mapping of the same name.
//!
//! Generated with the widgets' modules: generate it again, with them, rather than
//! editing it.

mod accordion;
mod accordion_item;
mod animation;
mod badge;
mod breadcrumb;
mod breadcrumb_item;
mod button;
mod callout;
mod card;
mod checkbox;
mod details;
mod dialog;
mod divider;
mod drawer;
mod input;
mod number_input;
mod page_layout;
mod pagination;
mod qr_code;
mod radio;
mod radio_group;
mod scroller;
mod segmented;
mod segmented_group;
mod skeleton;
mod slider;
mod spinner;
mod switch;
mod tab;
mod tab_group;
mod textarea;

pub use accordion::*;
pub use accordion_item::*;
pub use animation::*;
pub use badge::*;
pub use breadcrumb::*;
pub use breadcrumb_item::*;
pub use button::*;
pub use callout::*;
pub use card::*;
pub use checkbox::*;
pub use details::*;
pub use dialog::*;
pub use divider::*;
pub use drawer::*;
pub use input::*;
pub use number_input::*;
pub use page_layout::*;
pub use pagination::*;
pub use qr_code::*;
pub use radio::*;
pub use radio_group::*;
pub use scroller::*;
pub use segmented::*;
pub use segmented_group::*;
pub use skeleton::*;
pub use slider::*;
pub use spinner::*;
pub use switch::*;
pub use tab::*;
pub use tab_group::*;
pub use textarea::*;

/// Register every generated widget with `registration`, for all of its styles, and install
/// what each is made of.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    accordion::register(registration);
    accordion_item::register(registration);
    animation::register(registration);
    badge::register(registration);
    breadcrumb::register(registration);
    breadcrumb_item::register(registration);
    button::register(registration);
    callout::register(registration);
    card::register(registration);
    checkbox::register(registration);
    details::register(registration);
    dialog::register(registration);
    divider::register(registration);
    drawer::register(registration);
    input::register(registration);
    number_input::register(registration);
    page_layout::register(registration);
    pagination::register(registration);
    qr_code::register(registration);
    radio::register(registration);
    radio_group::register(registration);
    scroller::register(registration);
    segmented::register(registration);
    segmented_group::register(registration);
    skeleton::register(registration);
    slider::register(registration);
    spinner::register(registration);
    switch::register(registration);
    tab::register(registration);
    tab_group::register(registration);
    textarea::register(registration);
}
