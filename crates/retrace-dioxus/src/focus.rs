//! Taking the input focus, as the application asks with
//! [`MSG_FOCUS`](retrace_core::MSG_FOCUS) messages.
//!
//! See the crate documentation for an overview.

use dioxus::prelude::*;
use retrace_core::{ElementId, MSG_FOCUS};

use crate::app_root::APP_ROOT_CLASS;
use crate::element::ElementRef;
use crate::windows::WINDOW_CLASS;

/// The attribute that identifies the HTML element that takes the focus for an element,
/// by the element's ID, as in `"data-retrace-id": "{element.id()}"`: see
/// [`take_focus_on_request`].
pub const ATTR_ELEMENT_ID: &str = "data-retrace-id";

/// Take the input focus, if the application has asked `element` to, with a
/// [`MSG_FOCUS`] message since this was last called: a renderer of an element that can
/// take the focus calls this as it renders, and puts the [`ATTR_ELEMENT_ID`] attribute
/// on the HTML element that takes it.
///
/// A window's HTML element, which has the class `retrace-window` (or `retrace-app-root`,
/// the root's), takes the focus into the window: a control in it that has the focus
/// keeps it, and otherwise the first element in it that can take the focus, in document
/// order, takes it, or the window itself if none can.  Any other HTML element takes the
/// focus itself.
///
/// The request is the document's *focus target*, which replaces any earlier one, so the
/// last element to ask gets the focus.  It is taken once the app is visible (it may be
/// hidden until its assets have loaded), and the element's HTML element is rendered,
/// which may be a frame or so later.
pub fn take_focus_on_request(element: &ElementRef) {
    if !element.take_messages_named(MSG_FOCUS).is_empty() {
        let script = focus_request_script(element.id());
        spawn(async move {
            let _ = document::eval(&script).await;
        });
    }
}

/// The script that makes element `id` the document's focus target, and takes the focus
/// if the app is visible: once it is, the document has the function that takes it,
/// which [`take_focus_script`] defines.
pub(crate) fn focus_request_script(id: ElementId) -> String {
    format!(
        "window._RETRACE_FOCUS_TARGET={id};\
         window._RETRACE_TAKE_FOCUS && window._RETRACE_TAKE_FOCUS()"
    )
}

/// The script that defines the function that gives the focus to the document's focus
/// target, if there is one: see [`take_focus_on_request`].  The script that reveals an
/// app runs it, and calls the function.  If the target's HTML element isn't rendered
/// yet, the function tries again in each of the next 60 frames, unless another element
/// becomes the target first, and then gives up.
pub(crate) fn take_focus_script() -> String {
    format!(
        r#"window._RETRACE_TAKE_FOCUS = (frames = 0) => {{
  const id = window._RETRACE_FOCUS_TARGET;
  if (id === undefined) return;
  const target = document.querySelector(`[{ATTR_ELEMENT_ID}="${{id}}"]`);
  if (!target) {{
    if (frames < 60) requestAnimationFrame(() => {{
      if (window._RETRACE_FOCUS_TARGET === id) window._RETRACE_TAKE_FOCUS(frames + 1);
    }});
    else window._RETRACE_FOCUS_TARGET = undefined;
    return;
  }}
  window._RETRACE_FOCUS_TARGET = undefined;
  if (!target.matches(".{WINDOW_CLASS}, .{APP_ROOT_CLASS}")) {{
    target.focus();
    return;
  }}
  const active = document.activeElement;
  if (active !== target && target.contains(active)) return;
  const first = [...target.querySelectorAll("*")].find((element) =>
    (element.tabIndex >= 0 || element.shadowRoot?.delegatesFocus) &&
    !element.disabled && !element.closest("[inert]") &&
    element.getClientRects().length > 0);
  (first ?? target).focus();
}};"#
    )
}
