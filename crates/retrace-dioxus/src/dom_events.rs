//! The DOM event channel: how a widget reports DOM events that Dioxus can't, like a web
//! component's custom events, or the value of a form control that isn't a native input.
//!
//! Dioxus listens for HTML's own events, and only reads the values of native inputs.
//! A web component, though, may report the user's input with events of its own, like
//! Web Awesome's `wa-expand`, or with standard events whose values Dioxus can't read,
//! like a `<wa-input>`'s `input`.  So each document that the presenter renders in (the
//! app's, and each desktop popup's) has one channel to the presenter, which a script
//! reports such events with:
//!
//! ```js
//! window._RETRACE_REPORT?.(element, "value", element.value);
//! ```
//!
//! `element` is the HTML element of a Retrace element, which has its
//! [`ATTR_ELEMENT_ID`](crate::ATTR_ELEMENT_ID) attribute; the name is one that the
//! element's renderer handles, with [`on_dom_event`](crate::DioxusElement::on_dom_event);
//! and the value is a string, a number, a Boolean, or `null`.  A component library
//! installs the script that listens for the events and reports them, with
//! [`install_script`](crate::DioxusAppRegistration::install_script).  The function is
//! defined once the document's app is mounted; before that, nothing is reported.

use dioxus::prelude::*;
use retrace_core::{ElementId, PropValue};

use crate::element::ElementRef;

/// The handler of a DOM event reported through the channel: called with the element,
/// and the event's value.
pub type DomEventHandler = fn(&ElementRef, &PropValue<'_>);

/// The script of the channel, which defines the function that reports an event, and
/// keeps the channel open.
const CHANNEL_SCRIPT: &str = r#"
window._RETRACE_REPORT = (element, name, value) => {
  const id = element?.getAttribute?.("data-retrace-id");
  if (id != null) {
    dioxus.send([Number(id), name, value ?? null]);
  }
};
await new Promise(() => {});
"#;

/// Open the channel of the document that the calling component renders in, for the
/// elements of the app that `element` belongs to, for as long as the component is
/// mounted.  Each event is handled by the element with the reported ID, if it has a
/// handler for it.
pub(crate) fn use_dom_events(element: &ElementRef) {
    let element = element.clone();
    use_hook(move || {
        spawn(async move {
            let mut channel = document::eval(CHANNEL_SCRIPT);
            while let Ok((id, name, value)) = channel
                .recv::<(ElementId, String, serde_json::Value)>()
                .await
            {
                if let Some(target) = element.find(id) {
                    target.handle_dom_event(&name, &prop_value(value));
                }
            }
        });
    });
}

/// A reported value as a property value: a string, a number, a Boolean, or null for
/// anything else.
fn prop_value(value: serde_json::Value) -> PropValue<'static> {
    match value {
        serde_json::Value::String(text) => text.into(),
        serde_json::Value::Number(number) => number.as_f64().map_or(PropValue::Null, Into::into),
        serde_json::Value::Bool(flag) => flag.into(),
        _ => PropValue::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reported_values_are_property_values() {
        assert_eq!(prop_value(serde_json::json!("a")), PropValue::from("a"));
        assert_eq!(prop_value(serde_json::json!(2.5)), PropValue::from(2.5));
        assert_eq!(prop_value(serde_json::json!(true)), PropValue::from(true));
        assert_eq!(prop_value(serde_json::json!([1])), PropValue::Null);
    }
}
