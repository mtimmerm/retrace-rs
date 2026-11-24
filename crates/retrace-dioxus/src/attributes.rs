//! Passing an element's properties on to the attributes of an HTML element or a web
//! component.
//!
//! A widget library's renderer reflects a component's configuration attributes as
//! properties of its element, named in camel case (`mobileBreakpoint` for
//! `mobile-breakpoint`), and passes each one that is set on to the attribute with these.
//! An attribute whose property isn't set is left out, so the component's default
//! applies.

use crate::element::ElementRef;

/// The value of an attribute from the property `prop` of `element`: a string as it is,
/// or a number in its shortest decimal form (`600`, `0.5`).  `None`, which leaves the
/// attribute out, when the property is unset or of another type.
pub fn text_attribute(element: &ElementRef, prop: &str) -> Option<String> {
    let value = element.prop(prop);
    match value.as_number() {
        Some(number) => Some(number.to_string()),
        None => value.as_str().map(str::to_owned),
    }
}

/// A web component's boolean attribute from the Boolean property `prop` of `element`:
/// present, with an empty value, when the property is `true`, and left out otherwise.
/// A boolean attribute is on whenever it is present, whatever its value, and Dioxus
/// only knows HTML's own boolean attributes, like `disabled`, which it sets or removes
/// for a `bool`.
pub fn flag_attribute(element: &ElementRef, prop: &str) -> Option<&'static str> {
    element.prop(prop).as_bool().unwrap_or(false).then_some("")
}
