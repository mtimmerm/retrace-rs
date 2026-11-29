//! Columns: the columns of [Bulma's columns](https://bulma.io/documentation/columns/).
//!
//! Generated from the widget mapping `column.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `columns`.
pub const CONTAINER_STYLE_COLUMNS: &str = "columns";

/// Every style that the widget is registered for.
pub const COLUMN_STYLES: [&str; 1] = [CONTAINER_STYLE_COLUMNS];

/// The property for a column's width: Bulma's, a number of twelfths, `1` to `12`, or
/// a fraction, like `half`, `one-third`, `two-thirds`, `one-quarter`, or
/// `four-fifths`, or `narrow`, as wide as its content, or `full`.
pub const COLUMN_PROP_SIZE: &str = "size";

/// The property for the space before a column, in the sizes of
/// [`size`](COLUMN_PROP_SIZE), like `one-quarter`.
pub const COLUMN_PROP_OFFSET: &str = "offset";

/// Renders a container as a column of a [row of columns](crate::design_system::render_columns):
/// a `<div>` with Bulma's `column` class: the `columns` style
/// ([`CONTAINER_STYLE_COLUMNS`]).  The columns of a row share its width equally,
/// unless their [`size`](COLUMN_PROP_SIZE) property is set, and the
/// [`offset`](COLUMN_PROP_OFFSET) property puts space before one.  They are Bulma's
/// classes for them, and the [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s.
pub fn render_column(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("column"), if retrace_dioxus::truthy(&element.prop(COLUMN_PROP_SIZE)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("is-"), element.prop(COLUMN_PROP_SIZE)]) } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(COLUMN_PROP_OFFSET)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("is-offset-"), element.prop(COLUMN_PROP_OFFSET)]) } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`COLUMN_STYLES`], with `registration`, and install
/// what it is made of: `bulma/grid/columns.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/grid/columns.scss");
    for style in COLUMN_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_column),
        );
    }
}
