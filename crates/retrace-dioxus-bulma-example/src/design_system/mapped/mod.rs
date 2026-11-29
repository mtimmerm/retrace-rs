//! The widgets generated from their mappings: each module is generated from the widget
//! mapping of the same name.
//!
//! Generated with the widgets' modules: generate it again, with them, rather than
//! editing it.

mod button;
mod card;
mod checkbox;
mod input;
mod link_button;
mod menu;
mod menu_item;
mod menu_list;
mod page;
mod segmented;
mod segmented_group;
mod title;

pub use button::*;
pub use card::*;
pub use checkbox::*;
pub use input::*;
pub use link_button::*;
pub use menu::*;
pub use menu_item::*;
pub use menu_list::*;
pub use page::*;
pub use segmented::*;
pub use segmented_group::*;
pub use title::*;

/// Register every generated widget with `registration`, for all of its styles, and install
/// what each is made of.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    button::register(registration);
    card::register(registration);
    checkbox::register(registration);
    input::register(registration);
    link_button::register(registration);
    menu::register(registration);
    menu_item::register(registration);
    menu_list::register(registration);
    page::register(registration);
    segmented::register(registration);
    segmented_group::register(registration);
    title::register(registration);
}
