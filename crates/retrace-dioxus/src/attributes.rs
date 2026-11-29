//! Passing an element's properties on to the attributes of an HTML element or a web
//! component.
//!
//! A component library's renderer reflects a component's configuration attributes as
//! properties of its element, named in camel case (`mobileBreakpoint` for
//! `mobile-breakpoint`), and passes each one that is set on to the attribute with these.
//! An attribute whose property isn't set is left out, so the component's default
//! applies.

use std::rc::Rc;

use dioxus::core::AttributeValue;
use dioxus::prelude::{try_consume_context, use_context_provider};
use retrace_core::PropValue;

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

/// The value of an attribute from the slot `slot` of `element`: its runs of text,
/// concatenated, leaving out its elements (see [`Slot::text`](crate::Slot::text)).
/// `None`, which leaves the attribute out, when there is no text.  For a web component
/// that takes as an attribute what the element has as a slot, like a placeholder.
pub fn slot_text(element: &ElementRef, slot: &str) -> Option<String> {
    Some(element.slot(slot).text()).filter(|text| !text.is_empty())
}

/// The value of a Boolean attribute that Dioxus knows, from the Boolean property `prop`
/// of `element`: `true` when the property is `true`, and `false` otherwise.  Dioxus sets
/// or removes HTML's own boolean attributes, like `required`, for a Boolean, and sets
/// some attributes, like `checked`, as the HTML element's property, which is its current
/// state, where the attribute would only be its default.
pub fn bool_property(element: &ElementRef, prop: &str) -> bool {
    element.prop(prop).as_bool().unwrap_or(false)
}

/// A web component's boolean attribute from the Boolean property `prop` of `element`:
/// present, with an empty value, when the property is `true`, and left out otherwise.
/// A boolean attribute is on whenever it is present, whatever its value, and Dioxus
/// only knows HTML's own boolean attributes, like `disabled`, which it sets or removes
/// for a `bool`.
pub fn flag_attribute(element: &ElementRef, prop: &str) -> Option<&'static str> {
    element.prop(prop).as_bool().unwrap_or(false).then_some("")
}

//=============================================================================
// Values of generated widgets' expressions
//=============================================================================
//
// A generated widget computes its attributes' values, and its text, from its mapping's
// value expressions (see `ValueExpression`, with the `codegen` feature), each as a
// `PropValue`: these are what that code uses.

/// The value of an attribute: a string as it is, a number in its shortest decimal form
/// (`600`, `0.5`), a Boolean as one, and a pair of coordinates as `x,y`.  Null leaves
/// the attribute out.
pub fn attribute(value: PropValue<'_>) -> AttributeValue {
    match value {
        PropValue::Null => AttributeValue::None,
        PropValue::Bool(flag) => AttributeValue::Bool(flag),
        PropValue::String(text) => AttributeValue::Text(text),
        other => text_of(&other).map_or(AttributeValue::None, AttributeValue::Text),
    }
}

/// Whether `value` counts as true: a Boolean that is, a number other than zero, a
/// non-empty string, or coordinates.  Null doesn't.
pub fn truthy(value: &PropValue<'_>) -> bool {
    match value {
        PropValue::Null => false,
        PropValue::Bool(flag) => *flag,
        PropValue::Number(number) => *number != 0.0 && !number.is_nan(),
        PropValue::Coords(_) => true,
        PropValue::String(_) | PropValue::Str(_) => value.as_str().is_some_and(|s| !s.is_empty()),
    }
}

/// `value` as text: a string as it is, a number in its shortest decimal form, a Boolean
/// as `true` or `false`, and a pair of coordinates as `x,y`.  `None` for null.
pub fn text_of(value: &PropValue<'_>) -> Option<String> {
    match value {
        PropValue::Null => None,
        PropValue::Bool(flag) => Some(flag.to_string()),
        PropValue::Number(number) => Some(number.to_string()),
        PropValue::Coords((x, y)) => Some(format!("{x},{y}")),
        PropValue::String(_) | PropValue::Str(_) => value.as_str().map(str::to_owned),
    }
}

/// The text of `values` that isn't empty, separated by spaces, as in a list of classes;
/// null if there is none.
pub fn join_words(values: &[PropValue<'_>]) -> PropValue<'static> {
    let words: Vec<String> = values
        .iter()
        .filter_map(text_of)
        .filter(|word| !word.trim().is_empty())
        .collect();
    if words.is_empty() {
        PropValue::Null
    } else {
        PropValue::String(words.join(" "))
    }
}

/// The text of `values`, concatenated; null if any of them is null.
pub fn concat(values: &[PropValue<'_>]) -> PropValue<'static> {
    values
        .iter()
        .map(text_of)
        .collect::<Option<String>>()
        .map_or(PropValue::Null, PropValue::String)
}

/// `value` as a CSS length: a number is a number of pixels, as in `600px`, and a
/// string is a length as it is, as in `40rem`.  Null for anything else, and for an
/// empty string.
pub fn css_length(value: &PropValue<'_>) -> PropValue<'static> {
    match value {
        PropValue::Number(number) => PropValue::String(format!("{number}px")),
        _ => match value.as_str().map(str::trim) {
            Some(text) if !text.is_empty() => PropValue::String(text.to_owned()),
            _ => PropValue::Null,
        },
    }
}

/// `value` as a number: a number, or a string of one; `None` for anything else.
pub fn number_of(value: &PropValue<'_>) -> Option<f64> {
    value
        .as_number()
        .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
}

/// The sum of `values`, which are numbers, or strings of them; null if any isn't.
pub fn sum(values: &[PropValue<'_>]) -> PropValue<'static> {
    values
        .iter()
        .map(number_of)
        .sum::<Option<f64>>()
        .map_or(PropValue::Null, PropValue::Number)
}

/// Whether `a` is less than `b`, which are numbers, or strings of them; false if either
/// isn't.
pub fn less_than(a: &PropValue<'_>, b: &PropValue<'_>) -> bool {
    matches!((number_of(a), number_of(b)), (Some(a), Some(b)) if a < b)
}

/// The first of `values` that is [truthy], or null if none is.
pub fn first_truthy<'a, const N: usize>(values: [PropValue<'a>; N]) -> PropValue<'a> {
    values.into_iter().find(truthy).unwrap_or(PropValue::Null)
}

/// The text of the slot `slot` of `element`, like [`slot_text`], as a value: null when
/// there is none.
pub fn slot_value(element: &ElementRef, slot: &str) -> PropValue<'static> {
    slot_text(element, slot).map_or(PropValue::Null, PropValue::String)
}

/// The values that widgets provide to the widgets in them, by name: see
/// [`provide_values`].
#[derive(Clone, Default)]
struct ProvidedValues(Rc<Vec<(&'static str, PropValue<'static>)>>);

/// Provide `values`, by name, to the widgets rendered in the calling widget, which read
/// them with [`context_value`], along with those that the widgets around it provide,
/// unless it provides a value with the same name.  A radio group provides the name that
/// its radio buttons share, for one.
///
/// It is a hook, which a renderer calls as it renders, every time: the values are those
/// of the first time.
pub fn provide_values(values: &[(&'static str, PropValue<'_>)]) {
    let outer = try_consume_context::<ProvidedValues>();
    use_context_provider(|| {
        let mut all: Vec<_> = outer.map(|outer| (*outer.0).clone()).unwrap_or_default();
        for (name, value) in values {
            all.retain(|(n, _)| n != name);
            all.push((name, value.clone_static()));
        }
        ProvidedValues(Rc::new(all))
    });
}

/// The value named `name` that a widget around the calling widget
/// [provides](provide_values), or null if none does.
pub fn context_value(name: &str) -> PropValue<'static> {
    try_consume_context::<ProvidedValues>()
        .and_then(|values| {
            values
                .0
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, value)| value.clone())
        })
        .unwrap_or(PropValue::Null)
}
