//! Retrace support for element-based UIs.
//!
//! See the crate documentation for an overview.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use crate::core::{
    BuildContext, ChildPosition, CompletionContext, Node, NodeSite, RootSite, TextContentSink,
};
use crate::element_state::{ElementCompletionContext, ElementSlots, ElementState};
use crate::flex::{ErrorReporter, FlexObject, InterfaceKey, InterfaceRequest};
use crate::layout_context::{LayoutArea, SizedLayoutContext};
use crate::observables::{Listener, Observable, RwObservable};
use crate::prop_value::PropValue;
use crate::protocol::{
    ElementAppConnection, ElementAppHandler, ElementAppUpdateSink, ElementContentProvider,
    ElementContentSink, ElementId, SLOT_MAIN, TARGET_ID_ROOT,
};
use crate::standard_controls::DisplayControl;
use crate::{INPUT_CLICK, INPUT_REMOVE, MSG_FOCUS, WindowControl};

//=============================================================================
// Input handling
//=============================================================================

/// An object that handles input directed to an element.  Element nodes register
/// themselves with the app context under their element ID (see
/// [`ElementAppContext::alloc_id`]), and the app handler dispatches to them.
///
/// Event names arrive from the presenter as plain strings; a handler only reacts to
/// those it is listening for (see [`ElementNodeBase::input_received`]).
///
/// All methods but [`handle_content_refresh`](Self::handle_content_refresh) have default
/// no-op implementations, so that backward compatibility can be maintained when new
/// features are added.
pub trait ElementInputHandler: Send + Sync {
    /// Handle an event notification sent from the element.
    ///
    /// `name` may be one of the `INPUT_*` constants, or a custom event name.
    fn handle_input_event(&self, name: &str) {
        let _ = name;
    }

    /// Called when a value related to the element is changed via the UI (*not* when it
    /// is changed by the application).
    ///
    /// `name` is [`INPUT_VALUE`](crate::protocol::INPUT_VALUE) to indicate the "value of
    /// the element" for the element input controls.
    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        let _ = (name, value);
    }

    /// Called when the element sends an ad-hoc message.  A message has a name and a
    /// value, like a value input, but it doesn't indicate a change of state.
    fn handle_input_message(&self, name: &str, value: &PropValue<'_>) {
        let _ = (name, value);
    }

    /// Called to update content.  This should cause `complete` to be called on the
    /// children of the element in the named slots, and then the contents of those slots
    /// to be sent to `update_sink` if necessary.
    fn handle_content_refresh(
        &self,
        update_sink: &mut dyn ElementAppUpdateSink,
        slot_names: &[&'static str],
    );
}

/// Every element instance handles the input for its element through the hooks of
/// [`ElementNodeImpl`].
impl<T> ElementInputHandler for T
where
    T: DelegateProvider + Send + Sync,
    T::Target: ElementInputHandler,
{
    fn handle_input_event(&self, name: &str) {
        self.delegate_ref().handle_input_event(name)
    }

    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        self.delegate_ref().handle_input_value(name, value)
    }

    fn handle_input_message(&self, name: &str, value: &PropValue<'_>) {
        self.delegate_ref().handle_input_message(name, value)
    }

    fn handle_content_refresh(
        &self,
        update_sink: &mut dyn ElementAppUpdateSink,
        slot_names: &[&'static str],
    ) {
        self.delegate_ref()
            .handle_content_refresh(update_sink, slot_names)
    }
}

impl ElementInputHandler for dyn ElementNodeImplDelegate {
    #[inline]
    fn handle_input_event(&self, name: &str) {
        ElementNodeImpl::handle_input_event(self, name);
    }

    #[inline]
    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        ElementNodeImpl::handle_input_value(self, name, value);
    }

    #[inline]
    fn handle_input_message(&self, name: &str, value: &PropValue<'_>) {
        ElementNodeImpl::handle_input_message(self, name, value);
    }

    /// [`ElementInputHandler::handle_content_refresh`] for the element: complete the
    /// named slots and send their content where it changed.
    #[inline]
    fn handle_content_refresh(
        &self,
        update_sink: &mut dyn ElementAppUpdateSink,
        slot_names: &[&'static str],
    ) {
        ElementNodeImpl::handle_content_refresh(self, update_sink, slot_names);
    }
}

//=============================================================================
// Element Node Support
//=============================================================================

/// The trait for element node instances that delegate to an [`ElementNodeBase`].
///
/// An implementation should normally declare `#[delegate_trait(ElementNodeImplDelegate)]`,
/// which makes it a provider of the `dyn ElementNodeImplDelegate` target and so picks
/// up the blanket implementations of the traits implemented for that target:
///
/// - a [`Node`] whose lifecycle is run by the base (through the `*_impl` methods);
/// - an [`ElementControl`], the base control interface returned when the element is added to
///   the UI, forwarding to the base (through the `*_impl` methods);
/// - the [`ElementInputHandler`] for the element, which forwards input to the hooks
///   below.
///
/// The hooks are the [`ElementInputHandler`] methods.  Their default implementations
/// perform the base behaviour, [`ElementNodeBase::input_received`], which records the
/// event for [`has_event`](ElementControl::has_event) and refreshes the build that owns
/// the element.  Input controls override them to update their input state, and must then
/// call `input_received` themselves (as a subclass would call `super`).  They also
/// implement their own control interface for the instance struct, which a component's
/// `at` method can then return as an `Arc` of that trait.  The `*_impl` methods likewise
/// have defaults that call the base, for an instance to override where it needs to.
/// [`DisplayOnlyElementNode`] is the instance for elements that need no hooks.
///
/// Like every node, an instance is used through `&self`; input state needs interior
/// mutability (atomics or mutexes).
///
/// ```
/// # use std::sync::{Arc, Weak};
/// # use std::sync::atomic::{AtomicBool, Ordering};
/// # use delegate_trait::delegate_trait;
/// # use retrace::*;
/// # use retrace::PropValue;
/// # use retrace::DisplayControlExt;
/// /// A boolean input element that keeps the value the user chose.
/// #[delegate_trait(ElementNodeImplDelegate)]
/// struct Toggle {
///     base: ElementNodeBase,
///     value: AtomicBool,
/// }
/// impl ElementNodeImpl for Toggle {
///     fn base(&self) -> &ElementNodeBase {
///         &self.base
///     }
///     fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
///         if name == INPUT_VALUE && let Some(v) = value.as_bool() {
///             self.value.store(v, Ordering::Relaxed);
///         }
///         self.base().input_received(name);
///     }
/// }
///
/// fn make_toggle(ctx: &Arc<dyn BuildContext>) -> Arc<Toggle> {
///     let toggle = Arc::new_cyclic(|weak: &Weak<Toggle>| Toggle {
///         base: ElementNodeBase::new(ctx.clone(), "booleanInput", "switch", weak.clone()),
///         value: AtomicBool::new(false),
///     });
///     toggle.init_bool("value", false);
///     toggle
/// }
/// ```
#[delegate_trait(ElementNodeImplDelegate)]
pub trait ElementNodeImpl: Send + Sync {
    /// The base that supplies this instance's element and node machinery.
    fn base(&self) -> &ElementNodeBase;

    /// [`Node::complete`] for the element: create the element in the presenter on first
    /// completion, send its pending properties and listener changes, complete its slots,
    /// and then send its pending messages.  Returns `true` when the element was just
    /// created.
    fn complete_impl(&self, cx: &mut dyn CompletionContext) -> bool {
        self.base().complete(cx)
    }
    /// [`Node::render`] for the element: render the element's content into the target.
    fn render_impl(&self, target: &mut dyn FlexObject) {
        self.base().render(target)
    }
    /// [`Node::archive`] for the element: free the element in the presenter and clear its ID.
    fn archive_impl(&self) {
        self.base().archive();
    }

    /// Handle an event notification sent from the element.
    ///
    /// `name` may be one of the `INPUT_*` constants, or a custom event name.
    fn handle_input_event(&self, name: &str) {
        self.base().input_received(name);
    }

    /// Called when a value related to the element is changed via the UI (*not* when it
    /// is changed by the application).
    ///
    /// `name` is [`INPUT_VALUE`](crate::protocol::INPUT_VALUE) to indicate the "value of
    /// the element" for the element input controls.
    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        self.base().input_received(name);
        let _ = value;
    }

    /// Called when the element sends an ad-hoc message.  A message has a name and a
    /// value, like a value input, but it doesn't indicate a change of state.
    ///
    /// The default records it like any other input, for
    /// [`has_event`](ElementControl::has_event).
    fn handle_input_message(&self, name: &str, value: &PropValue<'_>) {
        self.base().input_received(name);
        let _ = value;
    }

    /// [`ElementInputHandler::handle_content_refresh`] for the element: complete the
    /// named slots and send their content where it changed.
    fn handle_content_refresh(
        &self,
        update_sink: &mut dyn ElementAppUpdateSink,
        slot_names: &[&'static str],
    ) {
        let base = self.base();
        if let Some(id) = base.id() {
            base.slots
                .complete(&base.ctx, id, Some(slot_names), false, Some(update_sink));
        }
    }
    /// [`DisplayControl::set_prop`] for the element: set a property on the element.
    fn set_prop_impl(&self, name: &'static str, value: PropValue<'_>) {
        self.base().set_prop(name, value)
    }

    /// [`DisplayControl::is_new`] for the element: whether the element is not yet in
    /// the UI.
    fn is_new_impl(&self) -> bool {
        self.base().is_new()
    }

    /// [`DisplayControl::send_message`] for the element: send a message to the element.
    fn send_message_impl(&self, name: &'static str, value: PropValue<'_>) {
        self.base().send_message(name, value)
    }

    /// [`ElementControl::slot`] for the element: get the position corresponding to a
    /// slot of the element.
    fn slot_impl<'x>(&'x self, name: &'static str) -> &'x dyn ChildPosition {
        self.base().slot(name)
    }

    /// [`ElementControl::has_event`] for the element: check whether the element received
    /// the named event in the previous UI iteration.
    fn has_event_impl(&self, name: &'static str) -> bool {
        self.base().has_event(name)
    }
}

/// The [`Node`] lifecycle of an element instance is that of its base.
impl Node for dyn ElementNodeImplDelegate {
    #[inline]
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        ElementNodeImpl::complete_impl(self, cx)
    }

    #[inline]
    fn render(&self, target: &mut dyn FlexObject) {
        ElementNodeImpl::render_impl(self, target)
    }

    #[inline]
    fn archive(&self) {
        ElementNodeImpl::archive_impl(self)
    }
}

impl DisplayControl for dyn ElementNodeImplDelegate {
    #[inline]
    fn set_prop(&self, name: &'static str, value: PropValue<'_>) {
        ElementNodeImpl::set_prop_impl(self, name, value)
    }

    #[inline]
    fn is_new(&self) -> bool {
        ElementNodeImpl::is_new_impl(self)
    }

    #[inline]
    fn send_message(&self, name: &'static str, value: PropValue<'_>) {
        ElementNodeImpl::send_message_impl(self, name, value)
    }
}

impl ElementControl for dyn ElementNodeImplDelegate {
    #[inline]
    fn slot<'x>(&'x self, name: &'static str) -> &'x dyn ChildPosition {
        ElementNodeImpl::slot_impl(self, name)
    }

    #[inline]
    fn has_event(&self, name: &'static str) -> bool {
        ElementNodeImpl::has_event_impl(self, name)
    }
}

//=============================================================================
// Element control interface
//=============================================================================

/// This is the basic control interface that is returned when an element node is added
/// to the UI.  Nodes that accept user input will return a sub-trait.
///
/// This interface allows all the properties of the element to be set (through
/// [`DisplayControl`]), all the slots to be filled, and its events to be read.
pub trait ElementControl: DisplayControl {
    /// Get the [`ChildPosition`] corresponding to a slot of the element.  Use [`SLOT_MAIN`]
    /// (the empty string) for the default/main slot.
    ///
    /// If you add nodes to a slot that the element doesn't use, they simply won't be
    /// rendered.  Callers must generally know that the slots they use are supported.
    ///
    /// The returned position belongs to the element node and stays valid for as long as
    /// the node does; it may be used alongside the positions of other slots.
    fn slot(&self, name: &'static str) -> &dyn ChildPosition;

    /// Check to see if this element has received the named event (includes input
    /// events and input values) in the previous UI iteration.
    ///
    /// A UI iteration starts when a node is used or reused.
    ///
    /// Calling this method in one iteration activates the listener for the event, so
    /// that it can be received in the next iteration.  When the event is then received,
    /// the UI that set the listener will be refreshed.
    fn has_event(&self, name: &'static str) -> bool;
}

/// Implement [`ElementControl`] for any ElementNodeImpl implementation that uses
/// `#[delegate_trait(ElementNodeImplDelegate)]`.
impl<T> ElementControl for T
where
    T: DelegateProvider + DisplayControl,
    T::Target: ElementControl,
{
    fn slot<'x>(&'x self, name: &'static str) -> &'x dyn ChildPosition {
        self.delegate_ref().slot(name)
    }

    fn has_event(&self, name: &'static str) -> bool {
        self.delegate_ref().has_event(name)
    }
}

//=============================================================================
// Element Node Base
//=============================================================================

/// The element and node machinery of an element instance: the element's identity,
/// pending properties, listener flags, and slots, together with the [`Node`] lifecycle
/// that creates, updates, and releases the element in the presenter.
///
/// A base is owned by an [`ElementNodeImpl`], which returns it from
/// [`ElementNodeImpl::base`].  The base's methods are the default behaviour of the
/// instance's `Node` lifecycle ([`complete`](Self::complete), [`render`](Self::render),
/// [`archive`](Self::archive)) and of its [`DisplayControl`] and [`ElementControl`]
/// interfaces ([`set_prop`](Self::set_prop), [`is_new`](Self::is_new),
/// [`send_message`](Self::send_message),
/// [`slot`](Self::slot), [`has_event`](Self::has_event)); an instance that overrides one of the `*_impl`
/// methods calls the base's version for the default, like a subclass calling `super`.
/// Slots are reached through [`ElementControl::slot`], which hands out the slot's own
/// position, valid for as long as the node lives.
///
/// The base registers the *instance* with the app as the element's
/// [`ElementInputHandler`], so it needs a weak reference to the instance, which the
/// instance's constructor obtains by building its `Arc` with [`Arc::new_cyclic`] (see
/// [`DisplayOnlyElementNode::new`]).  The element is created in the presenter
/// when the node is first completed, and freed when it is archived or dropped; a node
/// that is archived and later reused gets a fresh element.
pub struct ElementNodeBase {
    /// The context of the site the node was placed in.
    ctx: Arc<dyn BuildContext>,
    iface: &'static str,
    style: &'static str,
    /// The instance, as the input handler to register with the app.
    handler: Weak<dyn ElementInputHandler>,
    state: Mutex<ElementState>,
    /// The element's slots.
    slots: ElementSlots,
}

impl ElementNodeBase {
    /// Create the base of a new element node in the BUILDING state.
    ///
    /// `ctx` is the context of the site the node is being placed in; it must provide
    /// [`ElementAppContext`] or the node will never be completed.  `handler` is a weak
    /// reference to the input handler that can be registered to direct input to the element;
    /// this is normally the instance that owns the base, and is obtained with
    /// [`Arc::new_cyclic`].
    pub fn new(
        ctx: Arc<dyn BuildContext>,
        iface: &'static str,
        style: &'static str,
        handler: Weak<dyn ElementInputHandler>,
    ) -> Self {
        Self {
            ctx,
            iface,
            style,
            handler,
            state: Mutex::new(ElementState::new(None)),
            slots: ElementSlots::new(),
        }
    }

    /// Reuse the node in a new iteration of the UI.  A component's `at` method calls
    /// this when it reuses an existing instance.
    ///
    /// Unsent properties are discarded, and the listener flags for "this iteration"
    /// become the flags for "last iteration".
    pub fn reset(&self) {
        self.state.lock().reset();
    }

    /// The element's interface name.
    pub fn iface(&self) -> &'static str {
        self.iface
    }

    /// The element's style name.
    pub fn style(&self) -> &'static str {
        self.style
    }

    /// The element's ID in the presenter, if it has been created and not archived.
    pub fn id(&self) -> Option<ElementId> {
        self.state.lock().id()
    }

    /// The context of the site the node was placed in.
    pub fn context(&self) -> &Arc<dyn BuildContext> {
        &self.ctx
    }

    /// The app context of the node's build context, if the UI is element-based.
    pub fn app(&self) -> Option<&dyn ElementAppContext> {
        InterfaceKey::<dyn ElementAppContext>::get(&self.ctx)
    }

    /// The base behaviour for every item of input: record that the event was received
    /// and, if it is being listened for, refresh the build that owns the element.  The
    /// default [`ElementNodeImpl`] hooks consist of this call; hooks that override them
    /// call it themselves.
    ///
    /// Returns the listener's name, which is static, if the input was listened for and
    /// is the first of its name in this iteration; otherwise `None`.
    pub fn input_received(&self, name: &str) -> Option<&'static str> {
        let ret = self.state.lock().mark_event_received(name);
        if ret.is_some() {
            self.ctx.refresh_listener().fire();
        }
        ret
    }

    /// Release the element ID, if any.
    fn free_id(&self) {
        if let Some(id) = self.state.lock().id.take()
            && let Some(app) = self.app()
        {
            app.free_id(id);
        }
    }

    /// Set the value of a property on the element: the default behaviour of
    /// [`ElementNodeImpl::set_prop_impl`].
    pub fn set_prop(&self, name: &'static str, value: PropValue<'_>) {
        self.state.lock().set_prop(name, value);
    }

    /// Whether the element is new: not yet created in the presenter, because the node
    /// was just created or it's being reused after being archived.  The default
    /// behaviour of [`ElementNodeImpl::is_new_impl`].
    pub fn is_new(&self) -> bool {
        self.state.lock().id.is_none()
    }

    /// Set the value of a property on the element if it [`is_new`](Self::is_new): the
    /// same as [`DisplayControl::init_prop`], but directly on the base.
    pub fn init_prop(&self, name: &'static str, value: PropValue<'_>) {
        let mut state = self.state.lock();
        if state.id.is_none() {
            state.set_prop(name, value);
        }
    }

    /// Send a message to the element when it is next completed: the default behaviour
    /// of [`ElementNodeImpl::send_message_impl`].  Unlike a property, a message never
    /// replaces an earlier one with the same name.
    pub fn send_message(&self, name: &'static str, value: PropValue<'_>) {
        self.state.lock().send_message(name, value);
    }

    /// Get the position of a slot of the element, creating the slot if it doesn't exist
    /// yet: the default behaviour of [`ElementNodeImpl::slot_impl`].
    pub fn slot(&self, name: &'static str) -> &dyn ChildPosition {
        self.slots.get_or_add(name, &self.ctx)
    }

    /// Check whether the element received the named event in the previous UI
    /// iteration, and listen for it: the default behaviour of
    /// [`ElementNodeImpl::has_event_impl`].
    pub fn has_event(&self, name: &'static str) -> bool {
        self.state.lock().has_event(name)
    }

    /// Check whether the element has received the named event since it was last
    /// reset: input that the *next* iteration will report through
    /// [`has_event`](Self::has_event).  Unlike `has_event`, this doesn't listen for
    /// the event.
    pub fn has_event_incoming(&self, name: &'static str) -> bool {
        self.state.lock().has_event_incoming(name)
    }
    /// Create the element in the presenter on first completion, send pending properties
    /// and listener changes, complete the slots, and then send pending messages, so that
    /// a message acts on the element as the rest of the update leaves it.  Returns `true`
    /// when the element was just created, so that the parent re-renders to include it.
    pub fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        // Allocate the element on first completion.
        let (id, is_new) = match self.id() {
            Some(id) => (id, false),
            None => {
                let Some(app) = self.app() else {
                    return false;
                };
                let id = app.alloc_id(self.handler.clone());
                self.state.lock().id = Some(id);
                (id, true)
            }
        };

        if let Some(sink) = InterfaceKey::<dyn ElementAppUpdateSink>::get_mut(cx) {
            if is_new {
                sink.create_element(id, self.iface, self.style);
            }
            self.state.lock().complete(Some(sink));
            self.slots.complete(&self.ctx, id, None, is_new, Some(sink));
            self.state.lock().complete_messages(Some(sink));
        } else {
            self.state.lock().complete(None);
            self.slots.complete(&self.ctx, id, None, is_new, None);
            self.state.lock().complete_messages(None);
        }
        is_new
    }

    /// Add the element to the content being rendered.
    pub fn render(&self, target: &mut dyn FlexObject) {
        if let Some(id) = self.id()
            && let Some(sink) = InterfaceKey::<dyn ElementContentSink>::get_mut(target)
        {
            sink.add_element(id);
        }
    }

    /// Archive the slots and release the element.
    pub fn archive(&self) {
        self.slots.archive();
        self.state.lock().archive();
        self.free_id();
    }
}

impl Drop for ElementNodeBase {
    /// A node that is dropped without being archived still releases its element ID.
    fn drop(&mut self) {
        self.free_id();
    }
}

/// The element node for display-only elements: an [`ElementNodeBase`] and nothing else.
/// Display-only elements don't collect input, but they may still receive events that
/// they support (see [`ElementControl::has_event`]).
#[delegate_trait(ElementNodeImplDelegate)]
pub struct DisplayOnlyElementNode {
    base: ElementNodeBase,
}

impl DisplayOnlyElementNode {
    /// Create a display-only element node in the BUILDING state.
    ///
    /// `ctx` is the context of the site the node is being placed in; it must provide
    /// [`ElementAppContext`] or the node will never be completed.
    pub fn new(ctx: Arc<dyn BuildContext>, iface: &'static str, style: &'static str) -> Arc<Self> {
        Arc::new_cyclic(|weak: &Weak<Self>| Self {
            base: ElementNodeBase::new(ctx, iface, style, weak.clone()),
        })
    }
}

impl ElementNodeImpl for DisplayOnlyElementNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

//=============================================================================
// App context
//=============================================================================

/// In an element-based Retrace UI, this interface is provided by every build context
/// ([`NodeSite::context`]), and can be accessed with
/// `InterfaceKey::<dyn ElementAppContext>::get(ctx)`.
///
/// Typically, every node in an app will get the same instance of this interface.
pub trait ElementAppContext {
    /// Close the app: all of its windows, and any resources associated with it.  To
    /// close one window, remove it from the root instead.  See
    /// [`ElementAppConnection::close`].
    ///
    /// In environments where the application does not control its own exit, this will
    /// have no effect.
    fn close(&self);

    /// Ping the identified element.  An event with name
    /// [`INPUT_PONG`](crate::protocol::INPUT_PONG) will be sent to the targeted element
    /// as soon as possible after this call.
    ///
    /// If multiple pings are sent to the same element before a pong is dispatched, then a
    /// single pong will be sent to respond to all of them at once.
    fn ping(&self, target_id: ElementId);

    /// Allocate a new element ID.  This must be freed by calling
    /// [`free_id`](Self::free_id).
    ///
    /// Typically an ID will be allocated when a [`Node`] representing an element is added
    /// to a UI, and freed when the node is archived.
    ///
    /// Element IDs are used as array indexes, so they must be > 0 (the app's root has
    /// ID 0), and should be small integers.  They should be compact and reused where
    /// possible.
    ///
    /// `input_handler` receives the input events that target the element.  It is held
    /// weakly, so the registration does not keep the node alive; an ID whose handler has
    /// been dropped is reclaimed automatically.
    fn alloc_id(&self, input_handler: Weak<dyn ElementInputHandler>) -> ElementId;

    /// Free an element ID that was previously allocated by [`alloc_id`](Self::alloc_id).
    fn free_id(&self, id: ElementId);

    /// Get a listener that, when fired, requests a refresh of the contents of the
    /// targeted element slot.  Use [`TARGET_ID_ROOT`] and [`SLOT_MAIN`] to refresh the
    /// whole app.
    ///
    /// The same listener is returned for a slot every time, until it is disconnected.
    /// It can be fired at any time, from any thread.  It is disconnected (and firing it
    /// does nothing) once `target_id` is freed, and so stays disconnected if the ID is
    /// allocated again to another element, whose slots get listeners of their own.  If
    /// `target_id` isn't allocated, the listener is disconnected from the start.  The
    /// root's listeners disconnect when the app is gone.
    fn get_refresh_listener(
        &self,
        target_id: ElementId,
        slot_name: &'static str,
    ) -> Arc<dyn Listener>;
}

//=============================================================================
// Rendered content
//=============================================================================

/// The render target passed to [`Node::render`] in an
/// element-based UI.  It lends the presenter's [`ElementContentSink`] to the nodes being
/// rendered, both as itself and as the [`TextContentSink`] that the standard text nodes
/// use (both by `get_mut`).
pub struct ElementRenderTarget<'s> {
    sink: &'s mut dyn ElementContentSink,
}

impl<'s> ElementRenderTarget<'s> {
    /// Create a render target that writes to `sink`.
    pub fn new(sink: &'s mut dyn ElementContentSink) -> Self {
        Self { sink }
    }
}

impl<'s> FlexObject for ElementRenderTarget<'s> {
    fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
        // As in `ElementCompletionContext::provide`: the presenter's sink is borrowed
        // for the `set_element_slot` call, but an interface obtained through
        // `InterfaceKey` must be a `'static` type.  The borrow handed out is still
        // bounded by `'a`; only the trait object's own lifetime bound is widened.
        //
        // SAFETY: the reference stays bounded by `'a`, which is within `'s`, the borrow
        // of the sink; and neither `ElementContentSink` nor its supertrait
        // `TextContentSink` has any method or supertrait through which a `'static`
        // bound could be exploited, so widening the bound cannot be observed unsoundly.
        let sink: &'a mut (dyn ElementContentSink + 'static) = unsafe {
            std::mem::transmute::<
                &'a mut (dyn ElementContentSink + 's),
                &'a mut (dyn ElementContentSink + 'static),
            >(&mut *self.sink)
        };
        if request.wants::<dyn ElementContentSink>() {
            request.provide_mut::<dyn ElementContentSink>(sink);
        } else {
            request.provide_mut::<dyn TextContentSink>(sink);
        }
    }
}

/// Presents the rendered content of a [`NodeSite`] as an [`ElementContentProvider`],
/// for [`ElementAppUpdateSink::set_element_slot`].  The site is rendered straight into
/// the sink that the presenter supplies.
pub struct SiteContent<'a>(pub &'a mut NodeSite);

impl ElementContentProvider for SiteContent<'_> {
    fn get_element_content(&mut self, sink: &mut dyn ElementContentSink) {
        self.0.render(&mut ElementRenderTarget::new(sink));
    }
}

//=============================================================================
// App handler
//=============================================================================

/// Renders an app's root: the build procedure of the app's root element, which it is
/// given as a [`WindowControl`].
///
/// It fills the root's [`content`](WindowControl::content), whose items are the app's
/// windows, and may set the root's properties, send it messages, and respond to the
/// input that the windows don't consume: [`is_clicked`](WindowControl::is_clicked),
/// [`close_requested`](WindowControl::close_requested), and
/// [`take_message`](WindowControl::take_message) (for [`MSG_KEY`](crate::MSG_KEY), say).
/// It runs again whenever something it read changes, like any build procedure.
///
/// It returns whether the app should keep running: `false` closes it.
pub type WindowRenderer = dyn Fn(&dyn BuildContext, &dyn WindowControl) -> bool + Send + Sync;

/// An [`ElementAppHandler`] implementation that presents an app built by a
/// [`WindowRenderer`].  This can be sent to
/// [`ElementUiHost::run`](crate::protocol::ElementUiHost::run) to run it as an
/// application.
///
/// In order to render successfully, the app should be built from
/// element-protocol-compatible nodes, using [`ElementAppContext`],
/// [`ElementAppUpdateSink`], and [`ElementContentSink`] (usually through
/// [`DisplayOnlyElementNode`]).
///
/// The renderer builds the app's root element ([`TARGET_ID_ROOT`]), which the presenter
/// provides: each item in its content is a window, so the renderer controls the app's
/// windows and dialogs.
pub struct RetraceElementAppHandler {
    root_renderer: Arc<WindowRenderer>,
    error_reporter: Arc<dyn ErrorReporter>,
    /// Created by `handle_create`.
    app: Option<AppWindow>,
}

/// The live state of a created app: the root element, which the renderer is given as
/// its [`WindowControl`].
struct AppWindow {
    ctx: Arc<AppContext>,
    content_site: RootSite,
}

impl AppWindow {
    /// Build the root with `renderer`, and send the presenter what changed: the root's
    /// properties and listeners, its content if it changed (or regardless, if `force`),
    /// and then its messages.  Closes the app if the renderer says so.
    fn render(&self, renderer: &WindowRenderer, sink: &mut dyn ElementAppUpdateSink, force: bool) {
        // Last iteration's input becomes what `has_event` reports.
        self.ctx.root_state.lock().reset();
        let keep_running = renderer(&*self.ctx, self);
        // A message that the renderer didn't take is dropped, like an element's.
        self.ctx.input_message.lock().take();
        self.ctx.is_new.store(false, Ordering::Release);
        self.ctx.root_state.lock().complete(Some(&mut *sink));
        let mut cx =
            ElementCompletionContext::new(self.ctx.clone(), TARGET_ID_ROOT, SLOT_MAIN, &mut *sink);
        if self.content_site.complete(&mut cx) || force {
            sink.set_element_slot(
                TARGET_ID_ROOT,
                SLOT_MAIN,
                &mut SiteContent(&mut self.content_site.lock()),
            );
        }
        self.ctx
            .root_state
            .lock()
            .complete_messages(Some(&mut *sink));
        if !keep_running {
            self.ctx.connection.close();
        }
    }
}

impl RetraceElementAppHandler {
    /// Create a handler whose app's root element is built by `root_renderer`, reporting
    /// errors to `error_reporter`.
    pub fn new(root_renderer: Arc<WindowRenderer>, error_reporter: Arc<dyn ErrorReporter>) -> Self {
        Self {
            root_renderer,
            error_reporter,
            app: None,
        }
    }

    /// Dispatch input for `target_id` to its handler with `deliver`, then process the
    /// resulting refresh requests.  Shared by the input handler methods.
    fn dispatch_input(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementAppUpdateSink,
        what: &str,
        deliver: impl FnOnce(&dyn ElementInputHandler),
    ) {
        let Some(app) = &self.app else {
            self.error_reporter.report(
                "Input received before the app was created",
                &AppError(format!("element {target_id}, {what}")),
            );
            return;
        };
        app.ctx.set_refresh_pending();
        if let Some(handler) = app.ctx.input_handler(target_id) {
            deliver(&*handler);
        }
        self.process_refresh_requests(update_sink);
    }
    /// Process any refresh requests that have been made since the last call to this
    /// method, completing the targeted slots (or the root) and sending new content to the
    /// presenter where it changed.
    fn process_refresh_requests(&self, update_sink: &mut dyn ElementAppUpdateSink) {
        let Some(app) = &self.app else {
            return;
        };
        app.ctx.set_refresh_pending();
        let mut refresh_count = 0;
        loop {
            let requests = std::mem::take(&mut *app.ctx.refresh_requests.lock());
            if requests.is_empty() {
                break;
            }
            if refresh_count > 100 {
                self.error_reporter.report(
                    "Excessive refresh requests detected",
                    &AppError(
                        "Interrupting refresh processing due to excessive re-triggering.".into(),
                    ),
                );
                break;
            }
            refresh_count += 1;
            // The slots to refresh, per element, in request order.  A listener that
            // was disconnected since it was fired was for an ID that has been freed
            // (and perhaps allocated again to another element), so it is skipped.
            let mut targets: Vec<(ElementId, Vec<&'static str>)> = Vec::new();
            for listener in requests {
                if !listener.connected.load(Ordering::Acquire) {
                    continue;
                }
                match targets.iter_mut().find(|(id, _)| *id == listener.target_id) {
                    Some((_, slots)) => slots.push(listener.slot_name),
                    None => targets.push((listener.target_id, vec![listener.slot_name])),
                }
            }
            for (target_id, slot_names) in targets {
                if target_id == TARGET_ID_ROOT {
                    if slot_names.contains(&SLOT_MAIN) {
                        app.render(&*self.root_renderer, update_sink, false);
                    }
                } else if let Some(handler) = app.ctx.input_handler(target_id) {
                    handler.handle_content_refresh(update_sink, &slot_names);
                }
            }
        }
        app.ctx.refresh_pending.store(false, Ordering::Release);
        // A request that raced with the end of processing still needs a wake-up.
        if !app.ctx.refresh_requests.lock().is_empty()
            && !app.ctx.refresh_pending.swap(true, Ordering::AcqRel)
        {
            app.ctx.connection.ping(TARGET_ID_ROOT);
        }
        let mut registry = app.ctx.registry.lock();
        registry.free_ids_avail = registry.free_ids.len();
    }
}

impl ElementAppHandler for RetraceElementAppHandler {
    fn handle_create(
        &mut self,
        connection: Arc<dyn ElementAppConnection>,
        update_sink: &mut dyn ElementAppUpdateSink,
        layout_area: &Option<LayoutArea>,
    ) {
        let ctx = AppContext::new(connection, self.error_reporter.clone(), *layout_area);
        ctx.set_refresh_pending();
        let app = AppWindow {
            ctx: ctx.clone(),
            content_site: RootSite::new(ctx),
        };
        // The root element is the presenter's; the renderer builds it.
        app.render(&*self.root_renderer, update_sink, true);
        self.app = Some(app);
        self.process_refresh_requests(update_sink);
    }

    fn handle_drop(&mut self) {
        if let Some(app) = &self.app {
            app.content_site.archive();
        }
    }

    fn handle_input_event(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementAppUpdateSink,
        name: &str,
    ) {
        self.dispatch_input(target_id, update_sink, name, |handler| {
            handler.handle_input_event(name)
        });
    }

    fn handle_input_value(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementAppUpdateSink,
        name: &str,
        value: &PropValue<'_>,
    ) {
        self.dispatch_input(target_id, update_sink, name, |handler| {
            handler.handle_input_value(name, value)
        });
    }

    fn handle_input_message(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementAppUpdateSink,
        name: &str,
        value: &PropValue<'_>,
    ) {
        self.dispatch_input(target_id, update_sink, name, |handler| {
            handler.handle_input_message(name, value)
        });
    }

    /// The root's size is the app's layout area: changing it rebuilds whatever observed
    /// it.  No other element reports its size.
    fn handle_resize(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementAppUpdateSink,
        layout_area: &Option<LayoutArea>,
    ) {
        let Some(app) = &self.app else {
            self.error_reporter.report(
                "Resize received before the app was created",
                &AppError(format!("element {target_id}")),
            );
            return;
        };
        if target_id != TARGET_ID_ROOT || *app.ctx.layout.lock_read(None) == *layout_area {
            return;
        }
        app.ctx.set_refresh_pending();
        // Dropping the guard fires the listeners of the build procedures that read the
        // area, which request their refreshes.
        *app.ctx.layout.lock_change() = *layout_area;
        self.process_refresh_requests(update_sink);
    }
}

/// An error raised by the app machinery itself.
#[derive(Debug)]
struct AppError(String);

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AppError {}

//=============================================================================
// App context
//=============================================================================

/// The element ID registry.  Index 0 is the root and is never allocated.
struct Registry {
    handlers: Vec<Option<Registration>>,
    /// The freed IDs: those before `free_ids_avail` were freed before the current
    /// handler call and may be reused, and those after it were freed during the call.
    free_ids: Vec<ElementId>,
    /// The number of IDs at the start of `free_ids` that are available for reuse.  It
    /// is set to `free_ids.len()` at the end of each handler call, so an ID is never
    /// reused in the call that freed it: nothing in the call can mistake the new element
    /// for the old one, and the presenter has been sent every slot that held the old
    /// one before it sees the new one created.
    free_ids_avail: usize,
}

/// An allocated element ID: the element's input handler, and the refresh listeners
/// for its slots, which are disconnected when the ID is freed.
struct Registration {
    handler: Weak<dyn ElementInputHandler>,
    listeners: SlotListeners,
}

impl Drop for Registration {
    /// The ID is being freed: disconnect its refresh listeners.
    fn drop(&mut self) {
        self.listeners.disconnect();
    }
}

/// The refresh listeners for the slots of one element, made when they are first asked
/// for; the same listener is handed out for a slot every time, until it is
/// disconnected.
#[derive(Default)]
struct SlotListeners(Mutex<Vec<Arc<RefreshListener>>>);

impl SlotListeners {
    /// The listener for slot `slot_name` of element `target_id`, made if it doesn't
    /// exist yet.
    fn get(
        &self,
        app: &Weak<AppContext>,
        target_id: ElementId,
        slot_name: &'static str,
    ) -> Arc<RefreshListener> {
        let mut listeners = self.0.lock();
        if let Some(listener) = listeners.iter().find(|l| l.slot_name == slot_name) {
            return listener.clone();
        }
        let listener = RefreshListener::new(app.clone(), target_id, slot_name, true);
        listeners.push(listener.clone());
        listener
    }

    /// Disconnect every listener, and forget them all.
    fn disconnect(&self) {
        for listener in self.0.lock().drain(..) {
            listener.connected.store(false, Ordering::Release);
        }
    }
}

/// A refresh listener of an [`AppContext`]: firing it requests a refresh of one slot
/// of one element.  See [`ElementAppContext::get_refresh_listener`].
struct RefreshListener {
    app: Weak<AppContext>,
    /// This listener, so that firing it can queue it as a request.
    this: Weak<RefreshListener>,
    target_id: ElementId,
    slot_name: &'static str,
    /// Cleared when the element's ID is freed.  The root's is never cleared.
    connected: AtomicBool,
}

impl RefreshListener {
    fn new(
        app: Weak<AppContext>,
        target_id: ElementId,
        slot_name: &'static str,
        connected: bool,
    ) -> Arc<Self> {
        Arc::new_cyclic(|this| Self {
            app,
            this: this.clone(),
            target_id,
            slot_name,
            connected: AtomicBool::new(connected),
        })
    }
}

impl Listener for RefreshListener {
    fn fire(&self) {
        if let Some(app) = self.app.upgrade()
            && let Some(this) = self.this.upgrade()
            && self.connected.load(Ordering::Acquire)
        {
            app.request_refresh(this);
        }
    }

    fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Acquire) && self.app.strong_count() > 0
    }
}

/// The build context of the root site of a [`RetraceElementAppHandler`], and the
/// [`ElementAppContext`] of every node in the app.
struct AppContext {
    connection: Arc<dyn ElementAppConnection>,
    error_reporter: Arc<dyn ErrorReporter>,
    registry: Mutex<Registry>,
    /// The listeners that were fired, in order, each once: the slots to refresh.
    refresh_requests: Mutex<Vec<Arc<RefreshListener>>>,
    /// A `process_refresh_requests` call is pending, so no ping is needed to trigger
    /// one.
    refresh_pending: AtomicBool,
    root_state: Mutex<ElementState>,
    input_message: Mutex<Option<(&'static str, PropValue<'static>)>>,
    /// The layout context of the whole app, whose area is the size of its root element.
    layout: Arc<RwObservable<Option<LayoutArea>>>,
    is_new: AtomicBool,
    /// This context, for the refresh listeners it makes.
    this: Weak<AppContext>,
}

impl AppContext {
    fn new(
        connection: Arc<dyn ElementAppConnection>,
        error_reporter: Arc<dyn ErrorReporter>,
        layout_area: Option<LayoutArea>,
    ) -> Arc<Self> {
        Arc::new_cyclic(|weak: &Weak<AppContext>| AppContext {
            connection,
            error_reporter,
            registry: Mutex::new(Registry {
                handlers: vec![Some(Registration {
                    handler: weak.clone(),
                    listeners: SlotListeners::default(),
                })],
                free_ids: Vec::new(),
                free_ids_avail: 0,
            }),
            refresh_requests: Mutex::new(Vec::new()),
            refresh_pending: AtomicBool::new(false),
            root_state: Mutex::new(ElementState::new(Some(TARGET_ID_ROOT))),
            input_message: Mutex::new(None),
            layout: RwObservable::new(layout_area),
            is_new: AtomicBool::new(true),
            this: weak.clone(),
        })
    }

    /// Indicate that a call to `process_refresh_requests` is pending and will happen at
    /// some point in the near future.  This will prevent ping events from being sent to
    /// the presenter in order to trigger a refresh.
    fn set_refresh_pending(&self) {
        self.refresh_pending.store(true, Ordering::Release);
    }

    /// Request the refresh of the slot `listener` is for, and ping the presenter for
    /// it unless a ping is already pending.
    fn request_refresh(&self, listener: Arc<RefreshListener>) {
        {
            let mut requests = self.refresh_requests.lock();
            if !requests.iter().any(|l| Arc::ptr_eq(l, &listener)) {
                requests.push(listener);
            }
        }
        if !self.refresh_pending.swap(true, Ordering::AcqRel) {
            self.connection.ping(TARGET_ID_ROOT);
        }
    }

    /// The input handler registered for `id`, if it is still alive.  A registration
    /// whose handler has been dropped is reclaimed here.
    fn input_handler(&self, id: ElementId) -> Option<Arc<dyn ElementInputHandler>> {
        let mut registry = self.registry.lock();
        let slot = registry.handlers.get_mut(id as usize)?;
        let registration = slot.as_ref()?;
        match registration.handler.upgrade() {
            Some(handler) => Some(handler),
            None => {
                // Dropping the registration disconnects its refresh listeners.
                *slot = None;
                registry.free_ids.push(id);
                None
            }
        }
    }
}

/// Every build context in the app shares the app's [`SizedLayoutContext`], since the
/// slot contexts pass requests on to this one.
impl FlexObject for AppContext {
    fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
        request.provide::<dyn ElementAppContext>(self);
        request.provide::<SizedLayoutContext>(&*self.layout);
    }
}

impl BuildContext for AppContext {
    fn refresh_listener(&self) -> Arc<dyn Listener> {
        self.get_refresh_listener(TARGET_ID_ROOT, SLOT_MAIN)
    }
    fn error_reporter(&self) -> &dyn ErrorReporter {
        &*self.error_reporter
    }
}

impl ElementAppContext for AppContext {
    fn close(&self) {
        self.connection.close();
    }

    fn ping(&self, target_id: ElementId) {
        self.connection.ping(target_id);
    }

    fn alloc_id(&self, input_handler: Weak<dyn ElementInputHandler>) -> ElementId {
        let mut registry = self.registry.lock();
        let registration = Some(Registration {
            handler: input_handler,
            listeners: SlotListeners::default(),
        });
        // Take the last available ID.  An ID freed during this call may take its place,
        // but stays after the available ones.
        let got_id = (registry.free_ids_avail > 0).then(|| {
            registry.free_ids_avail -= 1;
            let index = registry.free_ids_avail;
            registry.free_ids.swap_remove(index)
        });
        if let Some(id) = got_id {
            registry.handlers[id as usize] = registration;
            id
        } else {
            let id = registry.handlers.len() as ElementId;
            registry.handlers.push(registration);
            id
        }
    }

    /// Free the ID.  Dropping its registration disconnects its refresh listeners.
    fn free_id(&self, id: ElementId) {
        let mut registry = self.registry.lock();
        if id != TARGET_ID_ROOT
            && let Some(slot) = registry.handlers.get_mut(id as usize)
            && slot.take().is_some()
        {
            registry.free_ids.push(id);
        }
    }

    fn get_refresh_listener(
        &self,
        target_id: ElementId,
        slot_name: &'static str,
    ) -> Arc<dyn Listener> {
        let registry = self.registry.lock();
        match registry
            .handlers
            .get(target_id as usize)
            .and_then(Option::as_ref)
        {
            Some(registration) => registration.listeners.get(&self.this, target_id, slot_name),
            // Not allocated: there is nothing to refresh.
            None => RefreshListener::new(self.this.clone(), target_id, slot_name, false),
        }
    }
}

impl ElementInputHandler for AppContext {
    fn handle_input_event(&self, name: &str) {
        if self.root_state.lock().mark_event_received(name).is_some() {
            self.refresh_listener().fire();
        }
    }

    /// Called when the element sends an ad-hoc message.  A message has a name and a
    /// value, like a value input, but it doesn't indicate a change of state.
    fn handle_input_message(&self, name: &str, value: &PropValue<'_>) {
        if let Some(found) = self.root_state.lock().mark_event_received(name) {
            *self.input_message.lock() = Some((found, value.clone_static()));
            self.refresh_listener().fire();
        }
    }

    fn handle_content_refresh(
        &self,
        update_sink: &mut dyn ElementAppUpdateSink,
        slot_names: &[&'static str],
    ) {
        // The root's content is refreshed by `RetraceElementAppHandler`, which holds the
        // renderer and the content site, rather than here, which would need the context
        // to hold them, and so itself.
        let _ = (update_sink, slot_names);
    }
}

/// The root's properties and messages are sent when the renderer is done.
impl DisplayControl for AppWindow {
    fn set_prop(&self, name: &'static str, value: PropValue<'_>) {
        self.ctx.root_state.lock().set_prop(name, value);
    }

    fn is_new(&self) -> bool {
        self.ctx.is_new.load(Ordering::Acquire)
    }

    fn send_message(&self, name: &'static str, value: PropValue<'_>) {
        self.ctx.root_state.lock().send_message(name, value);
    }
}
impl WindowControl for AppWindow {
    fn content(&self) -> &dyn ChildPosition {
        &self.content_site
    }

    fn is_clicked(&self) -> bool {
        self.ctx.root_state.lock().has_event(INPUT_CLICK)
    }

    fn close_requested(&self) -> bool {
        self.ctx.root_state.lock().has_event(INPUT_REMOVE)
    }

    fn take_message(&self, names: &[&'static str]) -> Option<(&'static str, PropValue<'static>)> {
        for name in names {
            self.ctx.root_state.lock().has_event(name);
        }
        let mut message = self.ctx.input_message.lock();
        if message
            .as_ref()
            .is_some_and(|(name, _)| names.contains(name))
        {
            message.take()
        } else {
            None
        }
    }

    fn take_focus(&self) {
        self.send_message(MSG_FOCUS, PropValue::Null);
    }
}
