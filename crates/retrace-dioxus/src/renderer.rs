//! Renderers: how each kind of element is presented.
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use dioxus::prelude::*;

use crate::element::ElementRef;

/// Renders the elements of one kind: given the element's interface and style, and a
/// signal of the element, it renders the element.
///
/// A renderer is called in the body of the element's own component,
/// [`RetraceElement`](crate::RetraceElement), and is usually as simple as rendering a
/// component of its own, passing it the signal.  Reading the signal subscribes the
/// reader to the element: the signal is notified whenever the element's state (its
/// properties, listeners, slots, or messages) changes, so whatever read it renders
/// again.  The presenter keeps the element's state in its
/// [`DioxusElement`](crate::DioxusElement), which the signal holds:
///
/// - read its properties with [`prop`](crate::DioxusElement::prop), the events the
///   application listens for with [`listens_for`](crate::DioxusElement::listens_for),
///   and its slots with [`slot`](crate::DioxusElement::slot);
/// - take its control messages with
///   [`take_messages`](crate::DioxusElement::take_messages);
/// - report the user's input with [`send_event`](crate::DioxusElement::send_event) and
///   [`send_value`](crate::DioxusElement::send_value).
///
/// Renderers are shared with the thread that runs Dioxus, so they are `Send + Sync`.
pub type DioxusRetraceRenderer =
    Arc<dyn Fn(&str, &str, ReadSignal<ElementRef>) -> Element + Send + Sync>;

/// A registered renderer, with the interface and style it was registered for.  Every
/// element refers to the one it is rendered with.
pub(crate) struct Registration {
    pub(crate) iface: Box<str>,
    pub(crate) style: Box<str>,
    pub(crate) renderer: DioxusRetraceRenderer,
}

impl Registration {
    /// A registration of `renderer` for `iface` and `style`.
    pub(crate) fn new(iface: &str, style: &str, renderer: DioxusRetraceRenderer) -> Arc<Self> {
        Arc::new(Self {
            iface: iface.into(),
            style: style.into(),
            renderer,
        })
    }

    /// Render `element` with the renderer.
    pub(crate) fn render(&self, element: ReadSignal<ElementRef>) -> Element {
        (self.renderer)(&self.iface, &self.style, element)
    }
}
