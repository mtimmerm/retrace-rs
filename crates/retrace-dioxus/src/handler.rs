//! Element handlers: how each kind of element is presented, and the factories that
//! create them.
//!
//! See the crate documentation for an overview.

use std::rc::Rc;

use dioxus::prelude::*;
use retrace::PropValue;

use crate::element::ElementRef;

/// Presents the elements of one kind (an `iface`/`style` combination).
///
/// The presenter keeps each element's protocol state (its properties, listeners, and
/// slots) in its [`DioxusElement`](crate::DioxusElement), so a handler only has to
/// present it.  Each element is rendered by a Dioxus component of its own,
/// [`RetraceElement`](crate::RetraceElement), whose body calls [`render`](Self::render):
/// the handler may use hooks there, under the usual rules (the same hooks, in the same
/// order, every time), to keep local state, run effects, or read the element's mounted
/// node.  The component is rendered again whenever the element's state changes, and not
/// when its parent is rendered for some other reason.
///
/// A handler is created for each element by its [`DioxusElementFactory`], so it may
/// also keep per-element state in its own fields.  Handlers live on the thread that runs
/// Dioxus, so they needn't be `Send` or `Sync`.
pub trait DioxusElementHandler: 'static {
    /// Render the element.
    ///
    /// Read the element's state through `element`: its properties with
    /// [`prop`](crate::DioxusElement::prop), the events the application listens for
    /// with [`listens_for`](crate::DioxusElement::listens_for), and its slots with
    /// [`slot`](crate::DioxusElement::slot).  Report the user's input with
    /// [`send_event`](crate::DioxusElement::send_event) and
    /// [`send_value`](crate::DioxusElement::send_value), usually from Dioxus event
    /// handlers that hold a clone of `element`.
    fn render(&self, element: &ElementRef) -> Element;

    /// Handle an ad-hoc message from the application's control.  See
    /// [`ElementAppUpdateSink::send_element_message`](retrace::ElementAppUpdateSink::send_element_message).
    /// Returns `true` if the element has to be rendered again.  The default ignores the
    /// message.
    fn handle_control_message(
        &self,
        element: &ElementRef,
        name: &str,
        value: &PropValue<'_>,
    ) -> bool {
        let _ = (element, name, value);
        false
    }
}

/// Creates the handler for each new element of one kind.  The host keeps one of these
/// for each supported `iface`/`style` combination; see
/// [`DioxusAppUiHost::register`](crate::DioxusAppUiHost::register).
///
/// Any `Fn(&str, &str) -> Rc<dyn DioxusElementHandler>`, given the element's `iface`
/// and `style`, is a factory.  Factories are shared with the thread that runs Dioxus, so
/// they are `Send + Sync`, though the handlers they create needn't be.
pub trait DioxusElementFactory: Send + Sync {
    /// Create the handler for a new element with the given `iface` and `style`.
    fn create(&self, iface: &str, style: &str) -> Rc<dyn DioxusElementHandler>;
}

impl<F> DioxusElementFactory for F
where
    F: Fn(&str, &str) -> Rc<dyn DioxusElementHandler> + Send + Sync,
{
    fn create(&self, iface: &str, style: &str) -> Rc<dyn DioxusElementHandler> {
        self(iface, style)
    }
}
