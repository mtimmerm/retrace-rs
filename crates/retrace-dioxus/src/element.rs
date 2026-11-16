//! Elements: the presenter's record of each element that an application creates, its
//! slots, and the component that renders it.
//!
//! See the crate documentation for an overview.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::ops::Deref;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use dioxus::core::{DynamicNode, Template, TemplateNode, VComponent, VText};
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

/// Something that can be rendered as an item in a slot: an element, or a run of text.
pub(crate) trait Renderable {
    /// Render the item: a new node each time.
    ///
    /// With no `key_index`, the node is unkeyed: for an item rendered as the only child
    /// of a node of its own, say.  Otherwise `key_index` is the item's index in its
    /// slot, and the node is keyed, uniquely among its siblings, since Dioxus requires
    /// siblings to be all keyed or all unkeyed.  Whether the key incorporates the index
    /// is up to the item: a run of text's does, and an element's doesn't.
    fn render(&self, key_index: Option<usize>) -> Element;
}

/// The template of every slot item's node: a single dynamic node, an element's
/// component or a run of text.  Dioxus compares templates by address, so there is one
/// copy.
static ITEM_TEMPLATE: Template = Template {
    roots: &[TemplateNode::Dynamic { id: 0 }],
    node_paths: &[&[0]],
    attr_paths: &[],
};

/// A slot item's node: `node` alone in [`ITEM_TEMPLATE`], with `key`, if any.
fn item_node(key: Option<String>, node: DynamicNode) -> Element {
    Ok(VNode::new(
        key,
        ITEM_TEMPLATE,
        Box::new([node]),
        Box::new([]),
    ))
}

/// A run of text in a slot.  The text that appears in the UI is canonicalized by the
/// [`ElementIndex`](crate::index::ElementIndex), so each distinct run of text is one
/// item, wherever it appears.
pub(crate) struct TextItem(pub(crate) Rc<str>);

/// A run of text renders as text, keyed by its index in its slot: the same text may
/// appear more than once in a slot.
impl Renderable for TextItem {
    fn render(&self, key_index: Option<usize>) -> Element {
        item_node(
            key_index.map(|index| format!("t{index}")),
            DynamicNode::Text(VText::new(&*self.0)),
        )
    }
}

/// The content of one of an element's slots: a shared list of items, elements and runs
/// of text, which a handler renders.
///
/// [`render`](Self::render) renders them all in place.  A handler that arranges them
/// itself renders each with [`iter_keyed`](Self::iter_keyed) as siblings, which Dioxus
/// requires to be all keyed or all unkeyed, or with
/// [`iter_unkeyed`](Self::iter_unkeyed) where each is the only child of a node of its
/// own.  A handler that wraps each item in a node of its own renders them keyed, and
/// keys each wrapper with its item's key
/// ([`VNodeInner::key`](dioxus::core::VNodeInner::key)).
///
/// An element renders as its [`RetraceElement`] component, so a handler renders each of
/// its slots, or each item in it, at most once: an element is rendered in one place.
#[derive(Clone, Default)]
pub struct Slot(Rc<[Rc<dyn Renderable>]>);

impl Slot {
    /// Render every item in place, keyed.
    pub fn render(&self) -> Element {
        rsx! {
            {self.iter_keyed()}
        }
    }

    /// Render each item, keyed uniquely among the others: for rendering them as
    /// siblings.
    pub fn iter_keyed(&self) -> impl Iterator<Item = Element> + '_ {
        self.0
            .iter()
            .enumerate()
            .map(|(index, item)| item.render(Some(index)))
    }

    /// Render each item, unkeyed: for rendering each as the only child of a node of its
    /// own.
    pub fn iter_unkeyed(&self) -> impl Iterator<Item = Element> + '_ {
        self.0.iter().map(|item| item.render(None))
    }
}

impl From<Vec<Rc<dyn Renderable>>> for Slot {
    fn from(items: Vec<Rc<dyn Renderable>>) -> Self {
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
    handler: Rc<dyn DioxusElementHandler>,
    error_reporter: Arc<dyn ErrorReporter>,
    router: Weak<dyn InputRouter>,
    state: RefCell<ElementState>,
    detached: Cell<bool>,
    /// Messages from the application's control, until they are taken.
    messages: RefCell<Vec<(Rc<str>, PropValue<'static>)>>,
    /// Marks the element's component for rendering, while it is mounted.
    invalidate: RefCell<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// The element itself, for the component that renders it.
    this: Weak<DioxusElement>,
}

impl DioxusElement {
    /// The element's ID.
    pub fn id(&self) -> ElementId {
        self.id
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

    /// Take the ad-hoc messages that the application's control has sent the element
    /// (see
    /// [`ElementAppUpdateSink::send_element_message`](retrace::ElementAppUpdateSink::send_element_message))
    /// since they were last taken, in order.
    ///
    /// A message renders the element again, so its component can take the messages as
    /// it renders.  They are kept until they are taken: those sent as the application
    /// creates the element are there when the component first renders.
    pub fn take_messages(&self) -> Vec<(Rc<str>, PropValue<'static>)> {
        self.messages.take()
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

    /// Keep a message from the application's control, whose name is interned, until
    /// the element's component takes it.
    pub(crate) fn queue_message(&self, name: Rc<str>, value: &PropValue<'_>) {
        self.messages
            .borrow_mut()
            .push((name, value.clone_static()));
        self.invalidate();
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
    /// Create an element, with no properties, listeners, or slot content.
    pub(crate) fn new(
        id: ElementId,
        handler: Rc<dyn DioxusElementHandler>,
        error_reporter: Arc<dyn ErrorReporter>,
        router: Weak<dyn InputRouter>,
    ) -> Self {
        Self(Rc::new_cyclic(|this| DioxusElement {
            id,
            handler,
            error_reporter,
            router,
            state: RefCell::default(),
            detached: Cell::new(false),
            messages: RefCell::default(),
            invalidate: RefCell::default(),
            this: this.clone(),
        }))
    }

    /// The element as a slot item.
    pub(crate) fn renderable(&self) -> Rc<dyn Renderable> {
        self.0.clone()
    }
}

/// An element renders as its [`RetraceElement`] component.  Its key doesn't depend on
/// its index, so it keeps its component when it moves among its siblings: it is the
/// element's address, not its ID: the application may reuse an ID in a later handler call, and
/// Dioxus may not render in between, so the key must tell the new element from the old
/// one, or the new one would take over the old one's component and hook state.  An
/// address can't be shared with another element that is still rendered, since the
/// rendered components hold the elements they render.
impl Renderable for DioxusElement {
    fn render(&self, key_index: Option<usize>) -> Element {
        let element = ElementRef(
            self.this
                .upgrade()
                .expect("an element is alive while borrowed"),
        );
        let key = key_index.map(|_| format!("e{:p}", self));
        let props = RetraceElementProps { element };
        let component = VComponent::new(RetraceElement, props, "RetraceElement");
        item_node(key, DynamicNode::Component(component))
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
        write!(f, "#{}", self.id)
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
