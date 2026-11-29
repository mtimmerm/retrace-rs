//! Columns: [Bulma's columns](https://bulma.io/documentation/columns/).
//!
//! Generated from the widget mapping `columns.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container+` style `columns`.
pub const CONTAINER_GROUP_STYLE_COLUMNS: &str = "columns";

/// Every style that the widget is registered for.
pub const COLUMNS_STYLES: [&str; 1] = [CONTAINER_GROUP_STYLE_COLUMNS];

/// The property for whether columns stay side by side on a narrow screen: a Boolean.
pub const COLUMNS_PROP_MOBILE: &str = "mobile";

/// The property for whether columns have no gap between them: a Boolean.
pub const COLUMNS_PROP_GAPLESS: &str = "gapless";

/// The property for whether columns that don't fit on a line wrap onto more lines,
/// rather than shrinking: a Boolean.
pub const COLUMNS_PROP_MULTILINE: &str = "multiline";

/// The property for whether columns narrower than the row are centered in it: a Boolean.
pub const COLUMNS_PROP_CENTERED: &str = "centered";

/// The property for whether columns are centered vertically: a Boolean.
pub const COLUMNS_PROP_VCENTERED: &str = "vcentered";

/// Renders a container group as Bulma's `columns`: a row of
/// [columns](crate::design_system::render_column), its containers, in the same style,
/// which share its width: the `columns` style ([`CONTAINER_GROUP_STYLE_COLUMNS`]).  On
/// a narrow screen, the columns are stacked, unless the [`mobile`](COLUMNS_PROP_MOBILE)
/// property is set.
///
/// The element's label, icon, and description slots aren't shown.  The
/// [`COLUMNS_PROP_GAPLESS`], [`COLUMNS_PROP_MULTILINE`], [`COLUMNS_PROP_CENTERED`], and
/// [`COLUMNS_PROP_VCENTERED`] properties are Bulma's classes for them, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s.
pub fn render_columns(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("columns"), if retrace_dioxus::truthy(&element.prop(COLUMNS_PROP_MOBILE)) { retrace_core::PropValue::from("is-mobile") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(COLUMNS_PROP_GAPLESS)) { retrace_core::PropValue::from("is-gapless") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(COLUMNS_PROP_MULTILINE)) { retrace_core::PropValue::from("is-multiline") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(COLUMNS_PROP_CENTERED)) { retrace_core::PropValue::from("is-centered") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(COLUMNS_PROP_VCENTERED)) { retrace_core::PropValue::from("is-vcentered") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`COLUMNS_STYLES`], with `registration`, and install
/// what it is made of: `bulma/grid/columns.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/grid/columns.scss");
    for style in COLUMNS_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER_GROUP,
            style,
            Arc::new(render_columns),
        );
    }
}
