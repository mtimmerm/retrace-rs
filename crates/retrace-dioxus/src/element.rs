//! Elements: the presenter's record of each element that an application creates, its
//! slots, and the component that renders it.
//!
//! See the crate documentation for an overview.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::ops::Deref;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use dioxus::core::{DynamicNode, Runtime, Template, TemplateNode, VComponent, VText};
use dioxus::prelude::*;
use retrace_core::{ElementAppHandler, ElementAppUpdateSink, ElementId, ErrorReporter, PropValue};

use crate::dom_events::DomEventHandler;
use crate::renderer::Registration;

/// The property for CSS classes of an element's HTML element, in addition to its
/// renderer's own: a space-separated list, like an HTML `class` attribute.  Every
/// renderer of this crate puts them on the outermost HTML element it renders, as
/// [`classes`](DioxusElement::classes) makes them, and so should those of widget
/// libraries.  On the root, they are for styles of the whole app, like a theme's dark
/// mode.
pub const PROP_CLASS: &str = "class";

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

    /// The element with ID `id`, if there is one: for the DOM events reported by its ID.
    fn element(&self, id: ElementId) -> Option<ElementRef>;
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

    /// The item's text, if it is a run of text.
    fn text(&self) -> Option<&str> {
        None
    }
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

    fn text(&self) -> Option<&str> {
        Some(&self.0)
    }
}

/// The content of one of an element's slots: a shared list of items, elements and runs
/// of text, which a renderer renders.
///
/// [`render`](Self::render) renders them all in place.  A renderer that arranges them
/// itself renders each with [`iter_keyed`](Self::iter_keyed) as siblings, which Dioxus
/// requires to be all keyed or all unkeyed, or with
/// [`iter_unkeyed`](Self::iter_unkeyed) where each is the only child of a node of its
/// own.  A renderer that wraps each item in a node of its own renders them keyed, and
/// keys each wrapper with its item's key
/// ([`VNodeInner::key`](dioxus::core::VNodeInner::key)).
///
/// An element renders as its [`RetraceElement`] component, so a renderer renders each
/// of its slots, or each item in it, at most once: an element is rendered in one
/// place.
#[derive(Clone, Default)]
pub struct Slot(Rc<[Rc<dyn Renderable>]>);

impl Slot {
    /// Whether the slot has no items: for a renderer that leaves out what would hold
    /// them.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The runs of text in the slot, concatenated, leaving out its elements: for a
    /// renderer that shows a slot's content as an attribute's text, like a placeholder.
    pub fn text(&self) -> String {
        self.0.iter().filter_map(|item| item.text()).collect()
    }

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

/// The signal that an element's component made, while the component is mounted, with
/// the runtime of the virtual DOM that it renders in.
struct ElementSignal {
    signal: Signal<ElementRef>,
    runtime: Weak<Runtime>,
}

/// The presenter's record of an element: its identity, its renderer, and the state that
/// the application set through the protocol.
///
/// An element is held through an [`ElementRef`].  The slots that contain it hold it, so
/// when the application reuses its ID for a new element, it stays in the UI until its
/// parent's slot is updated, as the protocol requires; but it is *detached*, and its
/// input is no longer reported.
pub struct DioxusElement {
    id: ElementId,
    registration: Arc<Registration>,
    error_reporter: Arc<dyn ErrorReporter>,
    router: Weak<dyn InputRouter>,
    state: RefCell<ElementState>,
    detached: Cell<bool>,
    /// Messages from the application's control, until they are taken.
    messages: RefCell<Vec<(Rc<str>, PropValue<'static>)>>,
    /// The handlers of the DOM events reported through the channel, by name, as the
    /// renderer last registered them.
    dom_handlers: RefCell<Vec<(&'static str, DomEventHandler)>>,
    /// The signal of the element that its component gives the renderer, while the
    /// component is mounted: notified whenever the element changes.
    signal: RefCell<Option<ElementSignal>>,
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

    /// The classes of the element's outermost HTML element: `base`, its renderer's own
    /// (a space-separated list, possibly empty), followed by the element's
    /// [`class`](PROP_CLASS) property, if it has one.
    pub fn classes(&self, base: &str) -> String {
        let class = self.prop(PROP_CLASS);
        let class = class.as_str().map_or("", str::trim);
        if class.is_empty() {
            base.to_owned()
        } else if base.is_empty() {
            class.to_owned()
        } else {
            format!("{base} {class}")
        }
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
    /// named [`INPUT_VALUE`](retrace_core::INPUT_VALUE).
    pub fn send_value(&self, name: &str, value: &PropValue<'_>) {
        self.route_input(&mut |handler, sink| {
            handler.handle_input_value(self.id, sink, name, value)
        });
    }

    /// Record that the user changed the property `name` to `value`, in the HTML element:
    /// a renderer calls this as it reports the change to the application, which doesn't
    /// send the new value back, since the element already shows it.  The element then
    /// renders with the value the HTML element has, so that when the application changes
    /// it back, that is a change that is rendered.
    ///
    /// For example, an expander's renderer that reports the user expanding it, with
    /// [`INPUT_EXPAND`](retrace_core::INPUT_EXPAND), records that its
    /// [`expanded`](retrace_core::PROP_EXPANDED) property is `true`.
    pub fn set_user_prop(&self, name: &str, value: &PropValue<'_>) {
        self.update_prop(name, value);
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
    /// [`ElementAppUpdateSink::send_element_message`](retrace_core::ElementAppUpdateSink::send_element_message))
    /// since they were last taken, in order.
    ///
    /// A message notifies the element's signal, so whatever read it renders again and
    /// can take the messages.  They are kept until they are taken: those sent as the
    /// application creates the element are there when it is first rendered.
    pub fn take_messages(&self) -> Vec<(Rc<str>, PropValue<'static>)> {
        self.messages.take()
    }

    /// Take the messages named `name` that the application's control has sent the
    /// element, like [`take_messages`](Self::take_messages), and leave the others: their
    /// values, in order.
    pub fn take_messages_named(&self, name: &str) -> Vec<PropValue<'static>> {
        let mut taken = Vec::new();
        self.messages.borrow_mut().retain(|(n, value)| {
            if **n == *name {
                taken.push(value.clone());
                false
            } else {
                true
            }
        });
        taken
    }

    /// Handle the DOM event `name` with `handler`, replacing any handler registered for
    /// it before: a renderer calls this as it renders, for each event that it reports
    /// through the [DOM event channel](crate::dom_events), which a script reports with
    /// the element's HTML element.  The handler is called with the element and the
    /// event's value, unless the element is detached.
    ///
    /// The handler is a function, not a closure, so that the element, which holds it,
    /// doesn't hold anything that holds the element.
    pub fn on_dom_event(&self, name: &'static str, handler: DomEventHandler) {
        let mut handlers = self.dom_handlers.borrow_mut();
        match handlers.iter_mut().find(|(n, _)| *n == name) {
            Some((_, h)) => *h = handler,
            None => handlers.push((name, handler)),
        }
    }

    /// Notify the element's signal, so that whatever read it renders again.  The
    /// presenter does whenever the element changes.
    ///
    /// The signal is written in the scope of the component that owns it, in the runtime
    /// of the virtual DOM it renders in (a desktop popup's is its own), rather than in
    /// whatever scope is current: the presenter changes elements while it handles input
    /// from any of them, and Dioxus warns about writes to a signal from outside its
    /// scope's subtree.  The signal is only here while its component is mounted, so its
    /// scope is alive.
    pub fn invalidate(&self) {
        let Some((mut signal, runtime)) = self
            .signal
            .borrow()
            .as_ref()
            .map(|owned| (owned.signal, owned.runtime.upgrade()))
        else {
            return;
        };
        // The value is the same element: writing it only notifies the readers.
        match runtime {
            Some(runtime) => runtime.in_scope(signal.origin_scope(), || drop(signal.write())),
            None => drop(signal.write()),
        }
    }

    /// Call the handler of the DOM event `name` with `value`, if there is one and the
    /// element isn't detached.
    pub(crate) fn handle_dom_event(&self, name: &str, value: &PropValue<'_>) {
        let handler = self
            .dom_handlers
            .borrow()
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, handler)| *handler);
        if let Some(handler) = handler
            && !self.detached.get()
            && let Some(this) = self.this.upgrade()
        {
            handler(&ElementRef(this), value);
        }
    }

    /// The element with ID `id` in the same app, if there is one.
    pub(crate) fn find(&self, id: ElementId) -> Option<ElementRef> {
        self.router.upgrade()?.element(id)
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

    /// Set the property `name`, which is interned.  A property of the same name that
    /// [`set_user_prop`](Self::set_user_prop) added takes the interned name.
    pub(crate) fn set_prop(&self, name: Rc<str>, value: &PropValue<'_>) {
        {
            let mut state = self.state.borrow_mut();
            let prop = state
                .props
                .iter_mut()
                .find(|(n, _)| Rc::ptr_eq(n, &name) || **n == *name);
            match prop {
                Some((n, v)) => {
                    *n = name;
                    v.set_value(value);
                }
                None => state.props.push((name, value.clone_static())),
            }
        }
        self.invalidate();
    }

    /// Set the property `name`, which may not be interned, and render the element again
    /// if it changed.  If the application has never set it, it is added with a name of
    /// its own, which [`set_prop`](Self::set_prop) replaces with the interned one when
    /// the application sets it.
    fn update_prop(&self, name: &str, value: &PropValue<'_>) {
        {
            let mut state = self.state.borrow_mut();
            match state.props.iter_mut().find(|(n, _)| **n == *name) {
                Some((_, v)) if *v == *value => return,
                Some((_, v)) => v.set_value(value),
                None => state.props.push((Rc::from(name), value.clone_static())),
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

/// A shared reference to a [`DioxusElement`]: what slots hold, what the element's signal
/// holds, and the prop of the element's component.  Two references are equal when they refer
/// to the same element.
#[derive(Clone)]
pub struct ElementRef(Rc<DioxusElement>);

impl ElementRef {
    /// Create an element, with no properties, listeners, or slot content.
    pub(crate) fn new(
        id: ElementId,
        registration: Arc<Registration>,
        error_reporter: Arc<dyn ErrorReporter>,
        router: Weak<dyn InputRouter>,
    ) -> Self {
        Self(Rc::new_cyclic(|this| DioxusElement {
            id,
            registration,
            error_reporter,
            router,
            state: RefCell::default(),
            detached: Cell::new(false),
            messages: RefCell::default(),
            dom_handlers: RefCell::default(),
            signal: RefCell::new(None),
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

/// The component that renders an element, with its renderer.
///
/// It gives the renderer a signal of the element, which the element notifies whenever
/// it changes, so that whatever read the signal renders again.  Slots key the component
/// by element, so an element whose ID is reused for a new one gets a component, and
/// hook state, of its own.
#[component]
pub fn RetraceElement(element: ElementRef) -> Element {
    let signal = use_hook(|| {
        let signal = Signal::new(element.clone());
        *element.signal.borrow_mut() = Some(ElementSignal {
            signal,
            runtime: Rc::downgrade(&Runtime::current()),
        });
        ReadSignal::from(signal)
    });
    let mounted = element.clone();
    use_drop(move || *mounted.signal.borrow_mut() = None);
    element.registration.clone().render(signal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AppSession, DioxusAppRegistration, DioxusAppUiHost};
    use dioxus::core::NoOpMutations;
    use retrace_core::{
        ElementAppConnection, ElementContentProvider, ElementContentSink, LayoutArea,
        PROP_EXPANDED, SLOT_MAIN, TARGET_ID_ROOT,
    };

    /// Places button 1 in the root when created, and on any input, empties the root
    /// and gives ID 1 to a new button that it doesn't place.
    struct Replacer;

    /// Slot content: element 1, or nothing.
    struct Content(bool);
    impl ElementContentProvider for Content {
        fn get_element_content(&mut self, sink: &mut dyn ElementContentSink) {
            if self.0 {
                sink.add_element(1);
            }
        }
    }

    impl ElementAppHandler for Replacer {
        fn handle_create(
            &mut self,
            _connection: Arc<dyn ElementAppConnection>,
            sink: &mut dyn ElementAppUpdateSink,
            _layout_area: &Option<LayoutArea>,
        ) {
            sink.create_element(1, "button", "plain");
            sink.set_element_slot(TARGET_ID_ROOT, SLOT_MAIN, &mut Content(true));
        }
        fn handle_input_event(
            &mut self,
            _target_id: ElementId,
            sink: &mut dyn ElementAppUpdateSink,
            _name: &str,
        ) {
            sink.set_element_slot(TARGET_ID_ROOT, SLOT_MAIN, &mut Content(false));
            sink.create_element(1, "button", "plain");
        }
    }

    struct Ignore;
    impl ErrorReporter for Ignore {
        fn report(&self, _context_message: &str, _error: &dyn std::error::Error) {}
    }

    /// Renders the root element.
    #[component]
    fn Root(session: AppSession) -> Element {
        rsx! {
            RetraceElement { element: session.root() }
        }
    }

    /// A button that reads its element, so the component holds a signal of it.
    fn render_button(_iface: &str, _style: &str, element: ReadSignal<ElementRef>) -> Element {
        let element = element();
        rsx! {
            button { {element.slot("label").render()} }
        }
    }

    #[test]
    fn an_element_is_freed_once_it_is_replaced_and_its_component_unmounts() {
        let mut host = DioxusAppUiHost::new(Arc::new(Ignore));
        host.register("button", "plain", Arc::new(render_button));
        let session = host.session(Box::new(Replacer));
        session.create(None);
        let mut dom = VirtualDom::new_with_props(
            Root,
            RootProps {
                session: session.clone(),
            },
        );
        dom.rebuild_in_place();

        let button = Rc::downgrade(&session.element(1).unwrap().0);
        // Mounted: its component, its signal, the root's slot, and the index hold it.
        assert!(button.upgrade().is_some());
        assert!(button.upgrade().unwrap().signal.borrow().is_some());

        // Removed from the root, and its ID given to a new element: once Dioxus renders,
        // its component unmounts, and nothing holds it any more.
        session.element(1).unwrap().send_event("go");
        dom.process_events();
        dom.render_immediate(&mut NoOpMutations);
        assert!(
            button.upgrade().is_none(),
            "the replaced element is still alive"
        );

        // The new element with its ID is alive, held by the index.
        assert!(session.element(1).is_some());
    }

    /// Creates expander 1, collapsed, and on any input, collapses it again.
    struct Collapser;

    impl ElementAppHandler for Collapser {
        fn handle_create(
            &mut self,
            _connection: Arc<dyn ElementAppConnection>,
            sink: &mut dyn ElementAppUpdateSink,
            _layout_area: &Option<LayoutArea>,
        ) {
            sink.create_element(1, "expander", "plain");
            sink.set_element_prop(1, PROP_EXPANDED, &false.into());
        }
        fn handle_input_event(
            &mut self,
            _target_id: ElementId,
            sink: &mut dyn ElementAppUpdateSink,
            _name: &str,
        ) {
            sink.set_element_prop(1, PROP_EXPANDED, &false.into());
        }
    }

    #[test]
    fn a_prop_the_user_changed_is_changed_back_by_the_application() {
        let host = DioxusAppUiHost::new(Arc::new(Ignore));
        let session = host.session(Box::new(Collapser));
        session.create(None);
        let expander = session.element(1).unwrap();

        // The user expands it: the element renders as expanded.
        expander.set_user_prop(PROP_EXPANDED, &true.into());
        assert_eq!(expander.prop(PROP_EXPANDED), PropValue::from(true));

        // The application collapses it, which replaces the user's value, rather than
        // adding another.
        expander.send_event("go");
        assert_eq!(expander.prop(PROP_EXPANDED), PropValue::from(false));
        assert_eq!(expander.state.borrow().props.len(), 1);

        // A property the application never set is added.
        expander.set_user_prop("other", &"x".into());
        assert_eq!(expander.prop("other"), PropValue::from("x"));
    }

    #[test]
    fn a_reported_dom_event_is_handled_by_the_element_with_its_id() {
        let host = DioxusAppUiHost::new(Arc::new(Ignore));
        let session = host.session(Box::new(Collapser));
        session.create(None);
        let expander = session.element(1).unwrap();
        expander.on_dom_event("expanded", |element, value| {
            element.set_user_prop(PROP_EXPANDED, value);
        });

        // The channel finds the element by its ID, through any element of the app.
        let found = session.root().find(1).unwrap();
        found.handle_dom_event("expanded", &true.into());
        assert_eq!(expander.prop(PROP_EXPANDED), PropValue::from(true));
        // An event it has no handler for is ignored.
        found.handle_dom_event("other", &false.into());
        assert_eq!(expander.prop(PROP_EXPANDED), PropValue::from(true));
        // A detached element reports nothing.
        expander.detach();
        found.handle_dom_event("expanded", &false.into());
        assert_eq!(expander.prop(PROP_EXPANDED), PropValue::from(true));
    }
}
