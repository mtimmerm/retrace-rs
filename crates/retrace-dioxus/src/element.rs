//! Elements: the presenter's record of each element that an application creates, its
//! slots, and the component that renders it.
//!
//! See the crate documentation for an overview.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::ops::Deref;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use dioxus::prelude::*;
use retrace::{ElementAppHandler, ElementAppUpdateSink, ElementId, ErrorReporter, PropValue};

use crate::handler::DioxusElementHandler;

//=============================================================================
// Input routing
//=============================================================================

/// What an element reports the user's input to: the session it belongs to, which calls
/// the application's handler with `deliver`.
pub(crate) trait InputRouter {
    /// Call `deliver` with the application's handler and an update sink for the elements,
    /// unless the app is closed.
    fn route_input(
        &self,
        deliver: &mut dyn FnMut(&mut dyn ElementAppHandler, &mut dyn ElementAppUpdateSink),
    );
}

//=============================================================================
// Slots
//=============================================================================

/// An item in an element's slot: an element, or a run of text.
#[derive(Clone, PartialEq)]
pub enum SlotItem {
    /// A child element.
    Element(ElementRef),
    /// Text.
    Text(Rc<str>),
}

impl SlotItem {
    /// The Dioxus key of the item, at `index` among its siblings: an element's is its
    /// own, wherever it is, and a run of text's is its position.  A handler that wraps
    /// each item of a slot in a node of its own keys the node with this.
    ///
    /// An element's key is its address, not its ID: the application may reuse an ID in
    /// a later handler call, and Dioxus may not render in between, so the key must tell
    /// the new element from the old one, or the new one would take over the old one's
    /// component and hook state.  An address can't be shared with another element that
    /// is still rendered, since the rendered components hold the elements they render.
    pub fn key(&self, index: usize) -> String {
        match self {
            SlotItem::Element(element) => format!("e{:p}", Rc::as_ptr(&element.0)),
            SlotItem::Text(_) => format!("t{index}"),
        }
    }

    /// Render the item, at `index` among its siblings: an element by its own component,
    /// and text as text, each with its [`key`](Self::key).
    pub fn render(&self, index: usize) -> Element {
        let key = self.key(index);
        match self {
            SlotItem::Element(element) => rsx! {
                RetraceElement { key: "{key}", element: element.clone() }
            },
            SlotItem::Text(text) => rsx! {
                Fragment { key: "{key}", "{text}" }
            },
        }
    }
}

/// The content of one of an element's slots: a shared list of [`SlotItem`]s, which
/// derefs to a slice of them.
#[derive(Clone, Default, PartialEq)]
pub struct Slot(Rc<[SlotItem]>);

impl Slot {
    /// Render every item in place: each element by its own component, and each run of
    /// text as text.
    pub fn render(&self) -> Element {
        rsx! {
            for (index , item) in self.iter().enumerate() {
                {item.render(index)}
            }
        }
    }
}

impl Deref for Slot {
    type Target = [SlotItem];

    #[inline]
    fn deref(&self) -> &[SlotItem] {
        &self.0
    }
}

impl From<Vec<SlotItem>> for Slot {
    fn from(items: Vec<SlotItem>) -> Self {
        Self(items.into())
    }
}

//=============================================================================
// Elements
//=============================================================================

/// The protocol state of an element.
#[derive(Default)]
///
/// The names are interned by the [`ElementIndex`](crate::index::ElementIndex), so the
/// setters find a name already present by pointer.
struct ElementState {
    props: Vec<(Rc<str>, PropValue<'static>)>,
    listeners: Vec<Rc<str>>,
    slots: Vec<(Rc<str>, Slot)>,
}

/// The presenter's record of an element: its identity, its handler, and the state that
/// the application set through the protocol.
///
/// An element is held through an [`ElementRef`].  The slots that contain it hold it, so
/// when the application reuses its ID for a new element, it stays in the UI until its
/// parent's slot is updated, as the protocol requires; but it is *detached*, and its
/// input is no longer reported.
pub struct DioxusElement {
    id: ElementId,
    iface: Rc<str>,
    style: Rc<str>,
    handler: Rc<dyn DioxusElementHandler>,
    error_reporter: Arc<dyn ErrorReporter>,
    router: Weak<dyn InputRouter>,
    state: RefCell<ElementState>,
    detached: Cell<bool>,
    /// Marks the element's component for rendering, while it is mounted.
    invalidate: RefCell<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl DioxusElement {
    /// The element's ID.
    pub fn id(&self) -> ElementId {
        self.id
    }

    /// The element's interface name.
    pub fn iface(&self) -> &str {
        &self.iface
    }

    /// The element's style.
    pub fn style(&self) -> &str {
        &self.style
    }

    /// The reporter for errors in the element, such as invalid property values.
    pub fn error_reporter(&self) -> &Arc<dyn ErrorReporter> {
        &self.error_reporter
    }

    /// Whether the application has reused the element's ID for another element.
    pub fn is_detached(&self) -> bool {
        self.detached.get()
    }

    /// The value of the property `name`, or null if it isn't set.
    pub fn prop(&self, name: &str) -> PropValue<'static> {
        self.state
            .borrow()
            .props
            .iter()
            .find(|(n, _)| **n == *name)
            .map_or(PropValue::Null, |(_, v)| v.clone())
    }

    /// Whether the application listens for the event or value `name`.
    pub fn listens_for(&self, name: &str) -> bool {
        self.state.borrow().listeners.iter().any(|n| **n == *name)
    }

    /// Whether the application listens for anything from the element.
    pub fn has_listeners(&self) -> bool {
        !self.state.borrow().listeners.is_empty()
    }

    /// The content of the slot `name`; empty if it was never set.
    pub fn slot(&self, name: &str) -> Slot {
        self.state
            .borrow()
            .slots
            .iter()
            .find(|(n, _)| **n == *name)
            .map(|(_, slot)| slot.clone())
            .unwrap_or_default()
    }

    /// Report the event `name` (one of the `INPUT_*` constants, or a custom name) to
    /// the application.
    pub fn send_event(&self, name: &str) {
        self.route_input(&mut |handler, sink| handler.handle_input_event(self.id, sink, name));
    }

    /// Report a changed value to the application: normally the element's own value,
    /// named [`INPUT_VALUE`](retrace::INPUT_VALUE).
    pub fn send_value(&self, name: &str, value: &PropValue<'_>) {
        self.route_input(&mut |handler, sink| {
            handler.handle_input_value(self.id, sink, name, value)
        });
    }

    /// Send an ad-hoc message to the application.  Like a value, a message has a name
    /// and a value, but it doesn't indicate a change of state.
    pub fn send_message(&self, name: &str, value: &PropValue<'_>) {
        self.route_input(&mut |handler, sink| {
            handler.handle_input_message(self.id, sink, name, value)
        });
    }

    /// Render the element again, if it is mounted.
    pub fn invalidate(&self) {
        if let Some(invalidate) = &*self.invalidate.borrow() {
            invalidate();
        }
    }

    /// Report input to the application, unless the element is detached.
    fn route_input(
        &self,
        deliver: &mut dyn FnMut(&mut dyn ElementAppHandler, &mut dyn ElementAppUpdateSink),
    ) {
        if !self.detached.get()
            && let Some(router) = self.router.upgrade()
        {
            router.route_input(deliver);
        }
    }

    // ---- Protocol updates, by the index's update sink -----------------------------

    pub(crate) fn detach(&self) {
        self.detached.set(true);
    }

    /// Set the property `name`, which is interned.
    pub(crate) fn set_prop(&self, name: Rc<str>, value: &PropValue<'_>) {
        {
            let mut state = self.state.borrow_mut();
            match state.props.iter_mut().find(|(n, _)| Rc::ptr_eq(n, &name)) {
                Some((_, v)) => v.set_value(value),
                None => state.props.push((name, value.clone_static())),
            }
        }
        self.invalidate();
    }

    /// Set the events listened for, whose names are interned.
    pub(crate) fn set_listeners(&self, events: Vec<Rc<str>>) {
        self.state.borrow_mut().listeners = events;
        self.invalidate();
    }

    /// Set the content of the slot `name`, which is interned.
    pub(crate) fn set_slot(&self, name: Rc<str>, content: Slot) {
        {
            let mut state = self.state.borrow_mut();
            match state.slots.iter_mut().find(|(n, _)| Rc::ptr_eq(n, &name)) {
                Some((_, slot)) => *slot = content,
                None => state.slots.push((name, content)),
            }
        }
        self.invalidate();
    }
}

/// A shared reference to a [`DioxusElement`]: what slots hold, what a handler is given,
/// and the prop of the element's component.  Two references are equal when they refer
/// to the same element.
#[derive(Clone)]
pub struct ElementRef(Rc<DioxusElement>);

impl ElementRef {
    /// Create an element, with no properties, listeners, or slot content.  Its `iface`
    /// and `style` are interned.
    pub(crate) fn new(
        id: ElementId,
        iface: Rc<str>,
        style: Rc<str>,
        handler: Rc<dyn DioxusElementHandler>,
        error_reporter: Arc<dyn ErrorReporter>,
        router: Weak<dyn InputRouter>,
    ) -> Self {
        Self(Rc::new(DioxusElement {
            id,
            iface,
            style,
            handler,
            error_reporter,
            router,
            state: RefCell::default(),
            detached: Cell::new(false),
            invalidate: RefCell::default(),
        }))
    }

    /// Give a message from the application's control to the element's handler.
    pub(crate) fn handle_control_message(&self, name: &str, value: &PropValue<'_>) {
        if self.handler.handle_control_message(self, name, value) {
            self.invalidate();
        }
    }
}

impl Deref for ElementRef {
    type Target = DioxusElement;

    #[inline]
    fn deref(&self) -> &DioxusElement {
        &self.0
    }
}

impl PartialEq for ElementRef {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for ElementRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{} {}/{}", self.id, self.iface, self.style)
    }
}

/// The component that renders an element, with its handler.
///
/// It registers itself with the element, so that changes to the element render it
/// again.  Slots key it by element, so an element whose ID is reused for a new one gets
/// a component, and hook state, of its own.
#[component]
pub fn RetraceElement(element: ElementRef) -> Element {
    use_hook(|| *element.invalidate.borrow_mut() = Some(dioxus::core::schedule_update()));
    let mounted = element.clone();
    use_drop(move || {
        mounted.invalidate.borrow_mut().take();
    });
    element.handler.clone().render(&element)
}
