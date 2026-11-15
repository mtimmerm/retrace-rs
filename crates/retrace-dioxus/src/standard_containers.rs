//! The standard containers: rows, columns, and stacks, laid out by the browser.
//!
//! See the crate documentation for an overview.

use dioxus::prelude::*;
use retrace::{PropValue, SLOT_MAIN};

use crate::element::ElementRef;
use crate::handler::DioxusElementHandler;

/// The property for the space between a container's children: a number of pixels, or
/// any CSS length.
pub const PROP_GAP: &str = "gap";

/// The property for where a container places its children along its direction: any
/// value of CSS `justify-content` (or, for a stack, `justify-items`).
pub const PROP_JUSTIFY: &str = "justify";

/// The property for where a container places each child across its direction: any
/// value of CSS `align-items`.
pub const PROP_ALIGN: &str = "align";

/// A CSS declaration for `property` from a property value: a number is a number of
/// pixels, and a string is used as it is.  Nothing for null or an empty string.
fn css(property: &str, value: &PropValue<'_>) -> String {
    match value {
        PropValue::Number(n) => format!("{property}: {n}px; "),
        _ => match value.as_str().map(str::trim) {
            Some(s) if !s.is_empty() => format!("{property}: {s}; "),
            _ => String::new(),
        },
    }
}

/// The style of a flex container in `direction`, from the element's properties.
fn flex_style(element: &ElementRef, direction: &str) -> String {
    format!(
        "display: flex; flex-direction: {direction}; {}{}{}",
        css("gap", &element.prop(PROP_GAP)),
        css("justify-content", &element.prop(PROP_JUSTIFY)),
        css("align-items", &element.prop(PROP_ALIGN)),
    )
}

/// Arranges the children in its main slot in a row, with the browser's flex layout.
/// The `gap`, `justify`, and `align` properties are passed on as CSS.
pub struct RowElement;

impl DioxusElementHandler for RowElement {
    fn render(&self, element: &ElementRef) -> Element {
        rsx! {
            div { class: "retrace-container retrace-row", style: flex_style(element, "row"),
                {element.slot(SLOT_MAIN).render()}
            }
        }
    }
}

/// Arranges the children in its main slot in a column, like [`RowElement`].
pub struct ColElement;

impl DioxusElementHandler for ColElement {
    fn render(&self, element: &ElementRef) -> Element {
        rsx! {
            div {
                class: "retrace-container retrace-col",
                style: flex_style(element, "column"),
                {element.slot(SLOT_MAIN).render()}
            }
        }
    }
}

/// Renders the children in its main slot in the same place, the last on top, in a
/// one-cell grid.  The `justify` property places them horizontally and `align`
/// vertically (as CSS `justify-items` and `align-items`).
pub struct StackElement;

impl DioxusElementHandler for StackElement {
    fn render(&self, element: &ElementRef) -> Element {
        let style = format!(
            "display: grid; grid-template-areas: \"stack\"; {}{}",
            css("justify-items", &element.prop(PROP_JUSTIFY)),
            css("align-items", &element.prop(PROP_ALIGN)),
        );
        let items = element
            .slot(SLOT_MAIN)
            .iter_keyed()
            .collect::<Result<Vec<_>, _>>()?;
        rsx! {
            div { class: "retrace-container retrace-stack", style,
                for item in items {
                    div {
                        key: "{item.key.as_deref().unwrap_or_default()}",
                        style: "grid-area: stack;",
                        {item}
                    }
                }
            }
        }
    }
}
