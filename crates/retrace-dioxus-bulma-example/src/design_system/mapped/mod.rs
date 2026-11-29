//! The widgets generated from their mappings: each module is generated from the widget
//! mapping of the same name.
//!
//! Generated with the widgets' modules: generate it again, with them, rather than
//! editing it.

mod blockquote;
mod bold;
mod button;
mod card;
mod checkbox;
mod cite;
mod code;
mod div;
mod emphasis;
mod icon;
mod input;
mod label;
mod link;
mod link_button;
mod mark;
mod menu;
mod menu_item;
mod menu_list;
mod number_input;
mod page;
mod para;
mod quote;
mod segmented;
mod segmented_group;
mod slider;
mod small;
mod span;
mod subscript;
mod superscript;
mod textarea;
mod title;

pub use blockquote::*;
pub use bold::*;
pub use button::*;
pub use card::*;
pub use checkbox::*;
pub use cite::*;
pub use code::*;
pub use div::*;
pub use emphasis::*;
pub use icon::*;
pub use input::*;
pub use label::*;
pub use link::*;
pub use link_button::*;
pub use mark::*;
pub use menu::*;
pub use menu_item::*;
pub use menu_list::*;
pub use number_input::*;
pub use page::*;
pub use para::*;
pub use quote::*;
pub use segmented::*;
pub use segmented_group::*;
pub use slider::*;
pub use small::*;
pub use span::*;
pub use subscript::*;
pub use superscript::*;
pub use textarea::*;
pub use title::*;

/// Register every generated widget with `registration`, for all of its styles, and install
/// what each is made of.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    blockquote::register(registration);
    bold::register(registration);
    button::register(registration);
    card::register(registration);
    checkbox::register(registration);
    cite::register(registration);
    code::register(registration);
    div::register(registration);
    emphasis::register(registration);
    icon::register(registration);
    input::register(registration);
    label::register(registration);
    link::register(registration);
    link_button::register(registration);
    mark::register(registration);
    menu::register(registration);
    menu_item::register(registration);
    menu_list::register(registration);
    number_input::register(registration);
    page::register(registration);
    para::register(registration);
    quote::register(registration);
    segmented::register(registration);
    segmented_group::register(registration);
    slider::register(registration);
    small::register(registration);
    span::register(registration);
    subscript::register(registration);
    superscript::register(registration);
    textarea::register(registration);
    title::register(registration);
}
