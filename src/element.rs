//! Retrace support for element-based UIs.
//!
//! This module provides support for building Retrace UIs that can target any
//! implementation of the element-based UI [`protocol`](crate::protocol).
//!
//! The pieces are:
//!
//! - [`RetracePanelHandler`]: an [`ElementPanelHandler`] that presents an
//!   [`EncapsulatedComponent`] as the contents of a panel.  It owns the root
//!   [`NodeSite`] and the panel context, and turns presenter callbacks into node
//!   lifecycle calls.
//! - [`ElementPanelContext`]: the interface that every build context in an
//!   element-based UI provides (`InterfaceKey::<dyn ElementPanelContext>::get(ctx)`),
//!   through which element nodes allocate IDs, register for input, and request
//!   refreshes.
//! - [`ElementNodeBase`] and [`ElementInstance`]: the [`Node`](crate::core::Node) implementation for
//!   elements, in the same delegation shape as the [`components`](crate::components)
//!   module.  An element node is a struct that owns an `ElementNodeBase`, implements
//!   `ElementInstance`, and declares `#[delegate_trait(ElementInstance)]`; blanket
//!   implementations then make it a `Node`, the [`ElementControl`] returned when the
//!   element is added to the UI, and the [`ElementInputHandler`] for the element.
//!   [`DisplayOnlyElementNode`] is the ready-made node for display-only elements.
//! - The interfaces that element nodes obtain from their contexts:
//!   [`ElementPanelUpdateSink`] from the [`CompletionContext`] passed to `complete`
//!   (with `get_mut`), and [`ElementContentSink`] from the render target passed to
//!   `render` (with `get_mut`).
//!
//! # How input and refreshes flow
//!
//! When an element node is first completed it allocates an element ID from the panel
//! context and registers itself (as an [`ElementInputHandler`]) for that ID.  The
//! presenter delivers input to the panel handler by element ID, and the handler passes
//! it straight to the node, which runs the [`ElementInstance`] hook, records the event
//! for [`has_event`](ElementControl::has_event) if it is being listened for, and then
//! calls the refresh procedure of its build context so that the build that owns the
//! element runs again.
//!
//! A build context inside an element slot refreshes by asking the panel context to
//! refresh that element's slot.  Refresh requests are collected and processed at the end
//! of the current presenter callback, or, when the request comes from elsewhere, after
//! the presenter answers a [ping](ElementPanelConnection::ping) of the panel root with
//! an [`INPUT_PONG`](crate::protocol::INPUT_PONG) event.  Processing a request completes
//! the targeted slot (or the root) and sends the new content to the presenter if it
//! changed.
//!
//! # Buffered updates
//!
//! Interfaces that nodes discover through `InterfaceKey` must be `'static` types, but
//! the sinks a presenter passes to a handler are borrowed trait objects that may refer to
//! the presenter's own frame.  The element layer therefore never hands a presenter sink
//! to a node directly: nodes write into [`ElementUpdateBuffer`] and [`ElementContent`],
//! which are replayed into the presenter's sink when the enclosing `complete` or
//! `render` returns.  The buffers double as a plain data model of the protocol that
//! presenters can use.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock, Weak};

use delegate_trait::{DelegateProvider, DelegateRef, delegate_trait};
use parking_lot::Mutex;

use crate::components::EncapsulatedComponent;
use crate::core::{
    BuildContext, ChildPosition, CompletionContext, NodeDelegate, NodeSite, RefreshProc, RootSite,
    TextContentSink,
};
use crate::flex::{ErrorReporter, FlexObject, InterfaceKey, InterfaceRequest};
use crate::protocol::{
    ElementContentProvider, ElementContentSink, ElementId, ElementPanelConnection,
    ElementPanelHandler, ElementPanelUpdateSink, ElementValue, SLOT_MAIN, TARGET_ID_ROOT,
};

//=============================================================================
// Input handling
//=============================================================================

/// An object that handles input directed to an element.  Element nodes register
/// themselves with the panel context under their element ID (see
/// [`ElementPanelContext::alloc_id`]), and the panel handler dispatches to them.
///
/// Event names arrive from the presenter as plain strings; a handler only reacts to
/// those it is listening for (see [`ElementNodeBase::mark_event_received`]).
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
    fn handle_input_value(&self, name: &str, value: &ElementValue) {
        let _ = (name, value);
    }

    /// Called when the size of the element changes, if the element reports size changes
    /// (most don't).
    fn handle_resize(&self, name: &str, width: f64, height: f64) {
        let _ = (name, width, height);
    }

    /// Called to update content.  This should cause `complete` to be called on the
    /// children of the element in the named slots, and then the contents of those slots
    /// to be sent to `update_sink` if necessary.
    fn handle_content_refresh(
        &self,
        update_sink: &mut dyn ElementPanelUpdateSink,
        slot_names: &[&'static str],
    );
}

/// Every element instance handles the input for its element through the hooks of
/// [`ElementInstance`].
impl<T> ElementInputHandler for T
where
    T: DelegateProvider<Target = dyn ElementInstance> + Send + Sync,
{
    fn handle_input_event(&self, name: &str) {
        self.delegate_ref().handle_input_event(name)
    }

    fn handle_input_value(&self, name: &str, value: &ElementValue) {
        self.delegate_ref().handle_input_value(name, value)
    }

    fn handle_resize(&self, name: &str, width: f64, height: f64) {
        self.delegate_ref().handle_resize(name, width, height)
    }

    fn handle_content_refresh(
        &self,
        update_sink: &mut dyn ElementPanelUpdateSink,
        slot_names: &[&'static str],
    ) {
        self.delegate_ref()
            .delegate()
            .handle_content_refresh(update_sink, slot_names)
    }
}

//=============================================================================
// Element Node Support
//=============================================================================

/// The trait for element node instances that delegate to an [`ElementNodeBase`].
///
/// An implementation should normally declare `#[delegate_trait(ElementInstance)]`, to pick
/// up some blanket implementations:
///
/// - a [`Node`](crate::core::Node) whose lifecycle is run by the base;
/// - an [`ElementControl`], the base control interface returned when the element is added to
///   the UI, forwarding to the base;
/// - the [`ElementInputHandler`] for the element, which forwards input to the hooks
///   below.
///
/// The hooks are the [`ElementInputHandler`] methods.  Their default implementations
/// perform the base behaviour, [`ElementNodeBase::input_received`], which records the
/// event for [`has_event`](ElementControl::has_event) and refreshes the build that owns
/// the element.  Input controls override them to update their input state, and must then
/// call `input_received` themselves (as a subclass would call `super`).  They also
/// implement their own control interface for the instance struct, which a component's
/// `at` method can then return as an `Arc` of that trait.  [`DisplayOnlyElementNode`]
/// is the instance for elements that need no hooks.
///
/// Like every node, an instance is used through `&self`; input state needs interior
/// mutability (atomics or mutexes).
///
/// ```
/// # use std::sync::Arc;
/// # use std::sync::atomic::{AtomicBool, Ordering};
/// # use delegate_trait::delegate_trait;
/// # use retrace::core::*;
/// # use retrace::element::*;
/// # use retrace::protocol::*;
/// /// A boolean input element that keeps the value the user chose.
/// #[delegate_trait(ElementInstance)]
/// struct Toggle {
///     base: ElementNodeBase,
///     value: AtomicBool,
/// }
/// impl ElementInstance for Toggle {
///     fn delegate(&self) -> &ElementNodeBase {
///         &self.base
///     }
///     fn handle_input_value(&self, name: &str, value: &ElementValue) {
///         if name == INPUT_VALUE && let Some(v) = value.as_bool() {
///             self.value.store(v, Ordering::Relaxed);
///         }
///         self.delegate().input_received(name);
///     }
/// }
///
/// fn make_toggle(ctx: &Arc<dyn BuildContext>) -> Arc<Toggle> {
///     let toggle = ElementNodeBase::new_instance(ctx.clone(), "booleanInput", "switch", |base| {
///         Toggle { base, value: AtomicBool::new(false) }
///     });
///     toggle.init_prop("value", false.into());
///     toggle
/// }
/// ```
pub trait ElementInstance: Send + Sync {
    /// The base that supplies this instance's element and node machinery.
    fn delegate(&self) -> &ElementNodeBase;

    /// Handle an event notification sent from the element.
    ///
    /// `name` may be one of the `INPUT_*` constants, or a custom event name.
    fn handle_input_event(&self, name: &str) {
        self.delegate().input_received(name);
    }

    /// Called when a value related to the element is changed via the UI (*not* when it
    /// is changed by the application).
    ///
    /// `name` is [`INPUT_VALUE`](crate::protocol::INPUT_VALUE) to indicate the "value of
    /// the element" for the element input controls.
    fn handle_input_value(&self, name: &str, value: &ElementValue) {
        self.delegate().input_received(name);
        let _ = value;
    }

    /// Called when the size of the element changes, if the element reports size changes
    /// (most don't).
    fn handle_resize(&self, name: &str, width: f64, height: f64) {
        self.delegate().input_received(name);
        let _ = (width, height);
    }
}

/// The [`Node`](crate::core::Node) lifecycle of an element instance is that of its base.
impl NodeDelegate for DelegateRef<'_, dyn ElementInstance> {
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        self.target.delegate().complete(cx)
    }

    fn render(&self, target: &mut dyn FlexObject) {
        self.target.delegate().render(target)
    }

    fn archive(&self) {
        self.target.delegate().archive()
    }
}

//=============================================================================
// Element control interface
//=============================================================================

/// This is the basic control interface that is returned when a display-only element node
/// is added to the UI.  Nodes that accept user input will return a sub-trait.
///
/// This interface allows all the properties of the element to be set and all the slots
/// to be filled.
pub trait ElementControl {
    /// Set a property on the element.  The set of properties that an element supports is
    /// determined by the element's `iface` and `style`, and by the presenter in use.
    ///
    /// It is not an error to set a property that isn't supported by the targeted element.
    /// It simply won't have the desired effect.
    ///
    /// It is also not an error to set a property with the wrong type of value.  It may
    /// work, or the property may be cleared.
    ///
    /// Callers must generally know that the properties they use are supported.
    ///
    /// Note that no attempt is made to avoid sending the prop to the underlying element
    /// unnecessarily by comparing the new value of the property to the old one.  If this
    /// method is called, then the prop will be set on the underlying element when the
    /// node is completed.
    fn set_prop(&self, name: &'static str, value: ElementValue);

    /// Set a default property value on the element.
    ///
    /// This is equivalent to [`set_prop`](Self::set_prop), but it only takes effect if
    /// the element is being newly added to the UI: if it was just created or it's being
    /// reused after being archived.
    fn init_prop(&self, name: &'static str, value: ElementValue);

    /// Get the [`NodeSite`] corresponding to a slot of the element.  Use [`SLOT_MAIN`]
    /// (the empty string) for the default/main slot.
    ///
    /// If you add nodes to a slot that the element doesn't use, they simply won't be
    /// rendered.  Callers must generally know that the slots they use are supported.
    ///
    /// The returned position belongs to the element node and stays valid for as long as
    /// the node does; it may be used alongside the positions of other slots.
    fn slot(&self, name: &'static str) -> &dyn ChildPosition;

    /// Check to see if this element has received the named event (includes input
    /// events, input values, and resizes) in the previous UI iteration.
    ///
    /// A UI iteration starts when a node is used or reused.
    ///
    /// Calling this method in one iteration activates the listener for the event, so
    /// that it can be received in the next iteration.  When the event is then received,
    /// the UI that set the listener will be refreshed.
    fn has_event(&self, name: &'static str) -> bool;
}

/// Implement [`ElementControl`] for any ElementInstance implementation that uses
/// `#[delegate_trait(ElementInstance)]`.
impl<T> ElementControl for T
where
    T: DelegateProvider<Target = dyn ElementInstance>,
{
    fn set_prop(&self, name: &'static str, value: ElementValue) {
        self.delegate_ref().delegate().set_prop(name, value)
    }

    fn init_prop(&self, name: &'static str, value: ElementValue) {
        self.delegate_ref().delegate().init_prop(name, value)
    }

    fn slot(&self, name: &'static str) -> &dyn ChildPosition {
        self.delegate_ref().target.delegate().slot(name)
    }

    fn has_event(&self, name: &'static str) -> bool {
        self.delegate_ref().delegate().has_event(name)
    }
}

//=============================================================================
// Element Node Base
//=============================================================================

// Listener flag bits, per event name.
/// Listener set this build iteration.
const LF_SET: u8 = 1;
/// Event received this build iteration.
const LF_RECEIVED: u8 = 2;
/// Reserved this build iteration.
const LF_RESERVED: u8 = 4;
/// Mask of the per-iteration bits.
const LF_ITERATION: u8 = LF_SET | LF_RECEIVED | LF_RESERVED;
/// Listener set last build iteration.
const LF_SET_LAST: u8 = LF_SET << 3;
/// Event received last build iteration.
const LF_RECEIVED_LAST: u8 = LF_RECEIVED << 3;
/// Listener currently set on the element in the presenter.
const LF_ON_ELEMENT: u8 = 64;
/// Reserved, not per iteration.
const LF_RESERVED_STATIC: u8 = 128;
/// Mask of the bits that survive a reset.
const LF_PERSISTENT: u8 = LF_ON_ELEMENT | LF_RESERVED_STATIC;

/// The slots of an element node: an append-only singly linked list.
///
/// Very few elements have more than one slot, slots are never removed, and each slot is
/// boxed with its link set once, so no lock is needed to walk the list, and a slot's
/// position can be handed out for as long as the node lives.
struct ElementSlots {
    head: OnceLock<Box<ElementSlot>>,
}

/// One slot of an element node: a named [`RootSite`], which is the slot's
/// [`ChildPosition`] and carries its lifecycle.
struct ElementSlot {
    name: &'static str,
    site: RootSite,
    next: OnceLock<Box<ElementSlot>>,
}

impl ElementSlots {
    const fn new() -> Self {
        Self {
            head: OnceLock::new(),
        }
    }

    /// The slot named `name`, appended with a site in context `ctx` if it does not exist
    /// yet.
    fn get_or_add(&self, name: &'static str, ctx: &Arc<dyn BuildContext>) -> &ElementSlot {
        let mut link = &self.head;
        loop {
            // Append here if the list ends; if another thread appended first, keep
            // walking from what it appended.
            let slot = link.get_or_init(|| {
                Box::new(ElementSlot {
                    name,
                    site: RootSite::new(ctx.clone()),
                    next: OnceLock::new(),
                })
            });
            if slot.name == name {
                return slot;
            }
            link = &slot.next;
        }
    }

    /// The slots in creation order.
    fn iter(&self) -> impl Iterator<Item = &ElementSlot> {
        std::iter::successors(self.head.get(), |slot| slot.next.get()).map(|slot| &**slot)
    }
}

/// The mutable state of an element node, other than its slots.
struct ElementState {
    /// The element's ID in the presenter, once created.
    id: Option<ElementId>,
    /// Properties set since the last `complete`, in order, without duplicate names.
    props: Vec<(&'static str, ElementValue)>,
    /// Listener flags per event name; see the `LF_*` constants.
    listener_flags: Vec<(&'static str, u8)>,
}

impl ElementState {
    fn flags_mut(&mut self, name: &str) -> Option<&mut u8> {
        self.listener_flags
            .iter_mut()
            .find(|(n, _)| *n == name)
            .map(|(_, f)| f)
    }
}

/// The element and node machinery of an element instance: the element's identity,
/// pending properties, listener flags, and slots, together with the [`Node`](crate::core::Node) lifecycle
/// that creates, updates, and releases the element in the presenter.
///
/// A base is owned by an [`ElementInstance`], which returns it from
/// [`ElementInstance::delegate`].  The base implements [`NodeDelegate`] (the instance's
/// `Node` lifecycle) and [`ElementControl`] (the instance's control interface).  Its
/// slots are reached through [`ElementControl::slot`], which hands out the slot's own
/// position, valid for as long as the node lives.
///
/// The base registers the *instance* with the panel as the element's
/// [`ElementInputHandler`], so it needs a weak reference to the instance: create
/// instances with [`new_instance`](Self::new_instance), or build the `Arc` yourself with
/// [`Arc::new_cyclic`] and [`new`](Self::new).  The element is created in the presenter
/// when the node is first completed, and freed when it is archived or dropped; a node
/// that is archived and later reused gets a fresh element.
pub struct ElementNodeBase {
    /// The context of the site the node was placed in.
    ctx: Arc<dyn BuildContext>,
    iface: String,
    style: String,
    /// The instance, as the input handler to register with the panel.
    handler: Weak<dyn ElementInputHandler>,
    state: Mutex<ElementState>,
    /// The element's slots.
    slots: ElementSlots,
}

impl ElementNodeBase {
    /// Create the base of a new element node in the BUILDING state.
    ///
    /// `ctx` is the context of the site the node is being placed in; it must provide
    /// [`ElementPanelContext`] or the node will never be completed.  `handler` is a weak
    /// reference to the instance that will own the base (see
    /// [`new_instance`](Self::new_instance) for the usual way to obtain it).
    pub fn new(
        ctx: Arc<dyn BuildContext>,
        iface: &str,
        style: &str,
        handler: Weak<dyn ElementInputHandler>,
    ) -> Self {
        Self {
            ctx,
            iface: iface.to_owned(),
            style: style.to_owned(),
            handler,
            state: Mutex::new(ElementState {
                id: None,
                props: Vec::new(),
                listener_flags: Vec::new(),
            }),
            slots: ElementSlots::new(),
        }
    }

    /// Create an element node instance in the BUILDING state.
    ///
    /// `make` receives the base, with the weak self-reference already in place, and
    /// returns the instance that owns it.  See [`ElementInstance`] for an example.
    pub fn new_instance<I: ElementInputHandler + 'static>(
        ctx: Arc<dyn BuildContext>,
        iface: &str,
        style: &str,
        make: impl FnOnce(ElementNodeBase) -> I,
    ) -> Arc<I> {
        Arc::new_cyclic(|weak: &Weak<I>| {
            let handler: Weak<dyn ElementInputHandler> = weak.clone();
            make(Self::new(ctx, iface, style, handler))
        })
    }

    /// Reuse the node in a new iteration of the UI.  A component's `at` method calls
    /// this when it reuses an existing instance.
    ///
    /// Unsent properties are discarded, and the listener flags for "this iteration"
    /// become the flags for "last iteration".
    pub fn reset(&self) {
        let mut state = self.state.lock();
        state.props.clear();
        for (_, flags) in &mut state.listener_flags {
            *flags = (*flags & LF_PERSISTENT) | ((*flags & LF_ITERATION) << 3);
        }
    }

    /// The element's interface name.
    pub fn iface(&self) -> &str {
        &self.iface
    }

    /// The element's style name.
    pub fn style(&self) -> &str {
        &self.style
    }

    /// The element's ID in the presenter, if it has been created and not archived.
    pub fn id(&self) -> Option<ElementId> {
        self.state.lock().id
    }

    /// The context of the site the node was placed in.
    pub fn context(&self) -> &Arc<dyn BuildContext> {
        &self.ctx
    }

    /// The panel context of the node's build context, if the UI is element-based.
    pub fn panel(&self) -> Option<&dyn ElementPanelContext> {
        InterfaceKey::<dyn ElementPanelContext>::get(&self.ctx)
    }

    /// Record that the named event was received.  The name is matched against the
    /// listeners registered through [`has_event`](ElementControl::has_event); if the
    /// event is being listened for and this is the first time it has been received in
    /// this iteration, the listener's static name is returned and the UI that set the
    /// listener should be refreshed.  Otherwise `None`: the event is not listened for,
    /// or was already received.
    pub fn mark_event_received(&self, name: &str) -> Option<&'static str> {
        let mut state = self.state.lock();
        let (registered, flags) = state.listener_flags.iter_mut().find(|(n, _)| *n == name)?;
        if *flags & LF_RECEIVED == 0 && *flags & (LF_SET | LF_SET_LAST) != 0 {
            *flags |= LF_RECEIVED;
            Some(registered)
        } else {
            None
        }
    }

    /// The base behaviour for every item of input: record that the event was received
    /// and, if it is being listened for, refresh the build that owns the element.  The
    /// default [`ElementInstance`] hooks consist of this call; hooks that override them
    /// call it themselves.
    pub fn input_received(&self, name: &str) {
        if self.mark_event_received(name).is_some() {
            (self.ctx.refresh_proc())();
        }
    }

    /// Release the element ID, if any.
    fn free_id(&self) {
        if let Some(id) = self.state.lock().id.take()
            && let Some(panel) = self.panel()
        {
            panel.free_id(id);
        }
    }

    /// Complete the element's slots (all of them, or only those named in `only`), and
    /// send the content of each to `sink` where it changed (or unconditionally, if
    /// `force`).
    fn complete_slots(
        &self,
        id: ElementId,
        only: Option<&[&'static str]>,
        force: bool,
        sink: &mut dyn ElementPanelUpdateSink,
    ) {
        for slot in self.slots.iter() {
            if only.is_some_and(|only| !only.contains(&slot.name)) {
                continue;
            }
            // Children complete into a fresh buffer, which is then replayed into the
            // sink we were given (which is itself normally a buffer).
            let mut slot_cx = ElementCompletionContext::new(self.ctx.clone(), id, slot.name);
            if slot.site.complete(&mut slot_cx) || force {
                slot_cx.updates_mut().set_element_slot(
                    id,
                    slot.name,
                    &mut SiteContent(&mut slot.site.lock()),
                );
            }
            slot_cx.into_updates().replay_into(sink);
        }
    }

    /// [`ElementInputHandler::handle_content_refresh`] for the element: complete the
    /// named slots and send their content where it changed.
    pub fn handle_content_refresh(
        &self,
        update_sink: &mut dyn ElementPanelUpdateSink,
        slot_names: &[&'static str],
    ) {
        if let Some(id) = self.id() {
            self.complete_slots(id, Some(slot_names), false, update_sink);
        }
    }
}

impl ElementControl for ElementNodeBase {
    fn set_prop(&self, name: &'static str, value: ElementValue) {
        let mut state = self.state.lock();
        if let Some((_, v)) = state.props.iter_mut().find(|(n, _)| *n == name) {
            *v = value;
        } else {
            state.props.push((name, value));
        }
    }

    fn init_prop(&self, name: &'static str, value: ElementValue) {
        if self.state.lock().id.is_none() {
            self.set_prop(name, value);
        }
    }

    fn slot(&self, name: &'static str) -> &dyn ChildPosition {
        &self.slots.get_or_add(name, &self.ctx).site
    }

    fn has_event(&self, name: &'static str) -> bool {
        // Add the event to the listener set so that it will be monitored.
        let mut state = self.state.lock();
        if state.flags_mut(name).is_none() {
            state.listener_flags.push((name, 0));
        }
        let flags = state.flags_mut(name).expect("present or just pushed");
        let received = *flags & LF_RECEIVED_LAST != 0;
        *flags |= LF_SET;
        received
    }
}

impl NodeDelegate for ElementNodeBase {
    /// Create the element in the presenter on first completion, send pending properties
    /// and listener changes, and complete the slots.  Returns `true` when the element was
    /// just created, so that the parent re-renders to include it.
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        // Allocate the element on first completion.
        let (id, is_new) = match self.id() {
            Some(id) => (id, false),
            None => {
                let Some(panel) = self.panel() else {
                    return false;
                };
                let id = panel.alloc_id(self.handler.clone());
                self.state.lock().id = Some(id);
                (id, true)
            }
        };

        // Gather everything to send while holding the lock, then send it without.
        let (props, listeners) = {
            let mut state = self.state.lock();
            let props: Vec<(&'static str, ElementValue)> = state.props.drain(..).collect();
            let mut changes = false;
            for (_, flags) in &mut state.listener_flags {
                if ((*flags ^ (*flags >> 6)) & LF_SET) != 0 {
                    // "set this iteration" differs from "set on element".
                    *flags ^= LF_ON_ELEMENT;
                    changes = true;
                }
            }
            let listeners: Option<Vec<&'static str>> = changes.then(|| {
                state
                    .listener_flags
                    .iter()
                    .filter(|(_, flags)| flags & LF_SET != 0)
                    .map(|(name, _)| *name)
                    .collect()
            });
            (props, listeners)
        };

        let Some(sink) = InterfaceKey::<dyn ElementPanelUpdateSink>::get_mut(cx) else {
            // Nothing can be sent to the presenter; what would have been sent is
            // discarded.
            return is_new;
        };

        if is_new {
            sink.create_element(id, &self.iface, &self.style);
        }
        for (name, value) in &props {
            sink.set_element_prop(id, name, value);
        }
        if let Some(listeners) = &listeners {
            sink.set_element_listeners(id, listeners);
        }
        self.complete_slots(id, None, is_new, sink);

        is_new
    }

    /// Add the element to the content being rendered.
    fn render(&self, target: &mut dyn FlexObject) {
        if let Some(id) = self.id()
            && let Some(sink) = InterfaceKey::<dyn ElementContentSink>::get_mut(target)
        {
            sink.add_element(id);
        }
    }

    /// Archive the slots and release the element.
    fn archive(&self) {
        for slot in self.slots.iter() {
            slot.site.archive();
        }
        {
            let mut state = self.state.lock();
            state.props.clear();
            state.listener_flags.clear();
        }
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
#[delegate_trait(ElementInstance)]
pub struct DisplayOnlyElementNode {
    base: ElementNodeBase,
}

impl DisplayOnlyElementNode {
    /// Create a display-only element node in the BUILDING state.
    ///
    /// `ctx` is the context of the site the node is being placed in; it must provide
    /// [`ElementPanelContext`] or the node will never be completed.
    pub fn new(ctx: Arc<dyn BuildContext>, iface: &str, style: &str) -> Arc<Self> {
        ElementNodeBase::new_instance(ctx, iface, style, |base| Self { base })
    }
}

impl ElementInstance for DisplayOnlyElementNode {
    fn delegate(&self) -> &ElementNodeBase {
        &self.base
    }
}

//=============================================================================
// Panel context
//=============================================================================

/// In an element-based Retrace UI, this interface is provided by every build context
/// ([`NodeSite::context`]), and can be accessed with
/// `InterfaceKey::<dyn ElementPanelContext>::get(ctx)`.
///
/// Typically, every node in a panel will get the same instance of this interface.
pub trait ElementPanelContext {
    /// Close the window/tab/etc. that contains the panel and release any resources
    /// associated with it.
    ///
    /// If this is the main window panel, then the application will close.
    ///
    /// In environments where the application does not control its own exit, attempting
    /// to close the main window will have no effect.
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
    /// Typically an ID will be allocated when a [`Node`](crate::core::Node) representing an element is added
    /// to a UI, and freed when the node is archived.
    ///
    /// Element IDs are used as array indexes, so they must be > 0 (the root panel has ID
    /// 0), and should be small integers.  They should be compact and reused where
    /// possible.
    ///
    /// `input_handler` receives the input events that target the element.  It is held
    /// weakly, so the registration does not keep the node alive; an ID whose handler has
    /// been dropped is reclaimed automatically.
    fn alloc_id(&self, input_handler: Weak<dyn ElementInputHandler>) -> ElementId;

    /// Free an element ID that was previously allocated by [`alloc_id`](Self::alloc_id).
    fn free_id(&self, id: ElementId);

    /// Request a refresh of the contents of the targeted element slot.
    ///
    /// This can be called at any time, from any thread.  Use [`TARGET_ID_ROOT`] and
    /// [`SLOT_MAIN`] to refresh the whole panel.
    fn request_content_refresh(&self, target_id: ElementId, slot_name: &'static str);
}

//=============================================================================
// Buffered content and updates
//=============================================================================

/// One item of element content: a child element or a run of text.
#[derive(Clone, Debug, PartialEq)]
pub enum ContentItem {
    /// A child element, by ID.
    Element(ElementId),
    /// A run of text.
    Text(String),
}

/// Recorded element content.
///
/// This is the render target passed to [`Node::render`](crate::core::Node::render) in an element-based UI: it
/// provides [`ElementContentSink`] and [`TextContentSink`] (both by `get_mut`) and
/// records what nodes write.  It is also an [`ElementContentProvider`] that replays the
/// recorded content into any sink.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ElementContent {
    items: Vec<ContentItem>,
}

impl ElementContent {
    /// Render `site` and return its content.
    pub fn of_site(site: &mut NodeSite) -> Self {
        let mut content = Self::default();
        site.render(&mut content);
        content
    }

    /// The recorded items, in order.
    pub fn items(&self) -> &[ContentItem] {
        &self.items
    }

    /// Take the recorded items.
    pub fn into_items(self) -> Vec<ContentItem> {
        self.items
    }
}

impl TextContentSink for ElementContent {
    fn add_text(&mut self, text: &str) {
        self.items.push(ContentItem::Text(text.to_owned()));
    }
}

impl ElementContentSink for ElementContent {
    fn add_element(&mut self, target_id: ElementId) {
        self.items.push(ContentItem::Element(target_id));
    }
}

impl ElementContentProvider for ElementContent {
    fn get_element_content(&mut self, sink: &mut dyn ElementContentSink) {
        for item in &self.items {
            match item {
                ContentItem::Element(id) => sink.add_element(*id),
                ContentItem::Text(text) => sink.add_text(text),
            }
        }
    }
}

impl FlexObject for ElementContent {
    fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
        if request.wants::<dyn ElementContentSink>() {
            request.provide_mut::<dyn ElementContentSink>(self);
        } else {
            request.provide_mut::<dyn TextContentSink>(self);
        }
    }
}

/// Presents the rendered content of a [`NodeSite`] as an [`ElementContentProvider`],
/// for [`ElementPanelUpdateSink::set_element_slot`].
pub struct SiteContent<'a>(pub &'a mut NodeSite);

impl ElementContentProvider for SiteContent<'_> {
    fn get_element_content(&mut self, sink: &mut dyn ElementContentSink) {
        ElementContent::of_site(self.0).get_element_content(sink);
    }
}

/// One recorded call on an [`ElementPanelUpdateSink`].
#[derive(Clone, Debug, PartialEq)]
pub enum ElementUpdate {
    /// [`ElementPanelUpdateSink::create_element`].
    CreateElement {
        /// The new element's ID.
        id: ElementId,
        /// The element interface name.
        iface: String,
        /// The element style name.
        style: String,
    },
    /// [`ElementPanelUpdateSink::set_element_listeners`].
    SetListeners {
        /// The element.
        id: ElementId,
        /// The complete set of event names to listen for.
        events: Vec<&'static str>,
    },
    /// [`ElementPanelUpdateSink::set_element_prop`].
    SetProp {
        /// The element.
        id: ElementId,
        /// The property name.
        name: &'static str,
        /// The property value.
        value: ElementValue,
    },
    /// [`ElementPanelUpdateSink::set_element_slot`].
    SetSlot {
        /// The element (or [`TARGET_ID_ROOT`]).
        id: ElementId,
        /// The slot name.
        slot: &'static str,
        /// The new content of the slot.
        content: ElementContent,
    },
}

/// An [`ElementPanelUpdateSink`] that records the calls made on it, so that they can be
/// [replayed](Self::replay_into) into another sink later.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ElementUpdateBuffer {
    updates: Vec<ElementUpdate>,
}

impl ElementUpdateBuffer {
    /// The recorded updates, in order.
    pub fn updates(&self) -> &[ElementUpdate] {
        &self.updates
    }

    /// Take the recorded updates.
    pub fn into_updates(self) -> Vec<ElementUpdate> {
        self.updates
    }

    /// Is the buffer empty?
    pub fn is_empty(&self) -> bool {
        self.updates.is_empty()
    }

    /// Make every recorded call on `sink`, in order, and clear the buffer.
    pub fn replay_into(&mut self, sink: &mut dyn ElementPanelUpdateSink) {
        for update in self.updates.drain(..) {
            match update {
                ElementUpdate::CreateElement { id, iface, style } => {
                    sink.create_element(id, &iface, &style)
                }
                ElementUpdate::SetListeners { id, events } => {
                    sink.set_element_listeners(id, &events)
                }
                ElementUpdate::SetProp { id, name, value } => {
                    sink.set_element_prop(id, name, &value)
                }
                ElementUpdate::SetSlot {
                    id,
                    slot,
                    mut content,
                } => sink.set_element_slot(id, slot, &mut content),
            }
        }
    }
}

impl ElementPanelUpdateSink for ElementUpdateBuffer {
    fn create_element(&mut self, target_id: ElementId, iface: &str, style: &str) {
        self.updates.push(ElementUpdate::CreateElement {
            id: target_id,
            iface: iface.to_owned(),
            style: style.to_owned(),
        });
    }

    fn set_element_listeners(&mut self, target_id: ElementId, events: &[&'static str]) {
        self.updates.push(ElementUpdate::SetListeners {
            id: target_id,
            events: events.to_vec(),
        });
    }

    fn set_element_prop(&mut self, target_id: ElementId, name: &'static str, value: &ElementValue) {
        self.updates.push(ElementUpdate::SetProp {
            id: target_id,
            name,
            value: value.clone(),
        });
    }

    fn set_element_slot(
        &mut self,
        target_id: ElementId,
        slot_name: &'static str,
        content: &mut dyn ElementContentProvider,
    ) {
        let mut recorded = ElementContent::default();
        content.get_element_content(&mut recorded);
        self.updates.push(ElementUpdate::SetSlot {
            id: target_id,
            slot: slot_name,
            content: recorded,
        });
    }
}

//=============================================================================
// Contexts
//=============================================================================

/// The [`CompletionContext`] passed to [`Node::complete`](crate::core::Node::complete) for nodes inside an element
/// slot (or the panel root).  It provides [`ElementPanelUpdateSink`] by `get_mut`
/// (backed by an [`ElementUpdateBuffer`]), and its child build contexts refresh the
/// slot it was created for.
///
/// Whoever creates the context is responsible for replaying the buffered updates into
/// the presenter's sink when the completion is done.
pub struct ElementCompletionContext {
    build_ctx: Arc<dyn BuildContext>,
    target_id: ElementId,
    slot_name: &'static str,
    updates: ElementUpdateBuffer,
}

impl ElementCompletionContext {
    /// Create a completion context for completing the nodes in slot `slot_name` of
    /// element `target_id`, whose build context is `build_ctx`.
    pub fn new(
        build_ctx: Arc<dyn BuildContext>,
        target_id: ElementId,
        slot_name: &'static str,
    ) -> Self {
        Self {
            build_ctx,
            target_id,
            slot_name,
            updates: ElementUpdateBuffer::default(),
        }
    }

    /// The updates recorded so far.
    pub fn updates_mut(&mut self) -> &mut ElementUpdateBuffer {
        &mut self.updates
    }

    /// Take the recorded updates.
    pub fn into_updates(self) -> ElementUpdateBuffer {
        self.updates
    }
}

impl FlexObject for ElementCompletionContext {
    fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
        request.provide_mut::<dyn ElementPanelUpdateSink>(&mut self.updates);
    }
}

impl CompletionContext for ElementCompletionContext {
    fn child_build_context(&self) -> Arc<dyn BuildContext> {
        Arc::new(ElementSlotBuildContext::new(
            self.build_ctx.clone(),
            self.target_id,
            self.slot_name,
        ))
    }
}

/// The build context of the nodes inside an element slot.  It forwards everything to
/// the panel's context except the refresh procedure, which requests a refresh of the
/// slot's content.
struct ElementSlotBuildContext {
    /// The panel-level context (slot contexts are flattened rather than chained).
    parent: Arc<dyn BuildContext>,
    refresh: RefreshProc,
}

impl ElementSlotBuildContext {
    fn new(parent: Arc<dyn BuildContext>, target_id: ElementId, slot_name: &'static str) -> Self {
        // Flatten: if the parent is itself a slot context, use its parent.
        let parent = match InterfaceKey::<ElementSlotBuildContext>::get(&parent) {
            Some(slot_ctx) => slot_ctx.parent.clone(),
            None => parent,
        };
        let refresh: RefreshProc = {
            let parent = parent.clone();
            Arc::new(move || {
                if let Some(panel) = InterfaceKey::<dyn ElementPanelContext>::get(&parent) {
                    panel.request_content_refresh(target_id, slot_name);
                }
            })
        };
        Self { parent, refresh }
    }
}

impl FlexObject for ElementSlotBuildContext {
    fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
        request.provide::<ElementSlotBuildContext>(self);
        self.parent.provide(request);
    }
}

impl BuildContext for ElementSlotBuildContext {
    fn refresh_proc(&self) -> RefreshProc {
        self.refresh.clone()
    }
    fn error_reporter(&self) -> &dyn ErrorReporter {
        self.parent.error_reporter()
    }
}

//=============================================================================
// Panel handler
//=============================================================================

/// An [`ElementPanelHandler`] implementation that presents an [`EncapsulatedComponent`]
/// as the panel contents.  This can be sent to
/// [`ElementUiHost::run`](crate::protocol::ElementUiHost::run) to run the Retrace
/// component as an application.
///
/// In order to render successfully, the application component should be built from
/// element-protocol-compatible nodes, using [`ElementPanelContext`],
/// [`ElementPanelUpdateSink`], and [`ElementContentSink`] (usually through
/// [`DisplayOnlyElementNode`]).
pub struct RetracePanelHandler {
    root_component: Box<dyn EncapsulatedComponent + Send>,
    error_reporter: Arc<dyn ErrorReporter + Send + Sync>,
    /// Created by `handle_create`.
    panel: Option<Panel>,
}

/// The live state of a created panel.
struct Panel {
    ctx: Arc<PanelContext>,
    root_site: RootSite,
}

impl RetracePanelHandler {
    /// Create a handler that presents `root_component`, reporting errors to
    /// `error_reporter`.
    pub fn new(
        root_component: Box<dyn EncapsulatedComponent + Send>,
        error_reporter: Arc<dyn ErrorReporter + Send + Sync>,
    ) -> Self {
        Self {
            root_component,
            error_reporter,
            panel: None,
        }
    }

    /// Dispatch input for `target_id` to its handler with `deliver`, then process the
    /// resulting refresh requests.  Shared by the input handler methods.
    fn dispatch_input(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementPanelUpdateSink,
        what: &str,
        deliver: impl FnOnce(&dyn ElementInputHandler),
    ) {
        let Some(panel) = &self.panel else {
            self.error_reporter.report(
                "Input received before the panel was created",
                &PanelError(format!("element {target_id}, {what}")),
            );
            return;
        };
        panel.ctx.set_refresh_pending();
        if let Some(handler) = panel.ctx.input_handler(target_id) {
            deliver(&*handler);
        }
        panel
            .ctx
            .process_refresh_requests(&panel.root_site, update_sink);
    }
}

impl ElementPanelHandler for RetracePanelHandler {
    fn handle_create(
        &mut self,
        connection: Arc<dyn ElementPanelConnection>,
        update_sink: &mut dyn ElementPanelUpdateSink,
    ) {
        let ctx = PanelContext::new(connection, self.error_reporter.clone());
        let root_site = RootSite::new(ctx.clone());
        ctx.set_refresh_pending();
        self.root_component.at(&root_site);
        let mut cx = ElementCompletionContext::new(ctx.clone(), TARGET_ID_ROOT, SLOT_MAIN);
        root_site.complete(&mut cx);
        cx.updates_mut().set_element_slot(
            TARGET_ID_ROOT,
            SLOT_MAIN,
            &mut SiteContent(&mut root_site.lock()),
        );
        cx.into_updates().replay_into(update_sink);
        ctx.process_refresh_requests(&root_site, update_sink);
        self.panel = Some(Panel { ctx, root_site });
    }

    fn handle_drop(&mut self) {
        if let Some(panel) = &self.panel {
            panel.root_site.archive();
        }
    }

    fn handle_input_event(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementPanelUpdateSink,
        name: &str,
    ) {
        self.dispatch_input(target_id, update_sink, name, |handler| {
            handler.handle_input_event(name)
        });
    }

    fn handle_input_value(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementPanelUpdateSink,
        name: &str,
        value: &ElementValue,
    ) {
        self.dispatch_input(target_id, update_sink, name, |handler| {
            handler.handle_input_value(name, value)
        });
    }

    fn handle_resize(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementPanelUpdateSink,
        name: &str,
        width: f64,
        height: f64,
    ) {
        self.dispatch_input(target_id, update_sink, name, |handler| {
            handler.handle_resize(name, width, height)
        });
    }
}

/// An error raised by the panel machinery itself.
#[derive(Debug)]
struct PanelError(String);

impl std::fmt::Display for PanelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PanelError {}

//=============================================================================
// Panel context
//=============================================================================

/// The element ID registry.  Index 0 is the root and is never allocated.
struct Registry {
    handlers: Vec<Option<Weak<dyn ElementInputHandler>>>,
    free_ids: Vec<ElementId>,
}

/// The build context of the root site of a [`RetracePanelHandler`], and the
/// [`ElementPanelContext`] of every node in the panel.
struct PanelContext {
    connection: Arc<dyn ElementPanelConnection>,
    error_reporter: Arc<dyn ErrorReporter + Send + Sync>,
    registry: Mutex<Registry>,
    /// Slots to refresh, per element, in request order.
    refresh_requests: Mutex<Vec<(ElementId, Vec<&'static str>)>>,
    /// A `process_refresh_requests` call is pending, so no ping is needed to trigger
    /// one.
    refresh_pending: AtomicBool,
    /// The root build context's refresh procedure (weakly bound to this context).
    refresh: RefreshProc,
}

impl PanelContext {
    fn new(
        connection: Arc<dyn ElementPanelConnection>,
        error_reporter: Arc<dyn ErrorReporter + Send + Sync>,
    ) -> Arc<Self> {
        Arc::new_cyclic(|weak: &Weak<PanelContext>| {
            let weak = weak.clone();
            let refresh: RefreshProc = Arc::new(move || {
                if let Some(ctx) = weak.upgrade() {
                    ctx.request_content_refresh(TARGET_ID_ROOT, SLOT_MAIN);
                }
            });
            PanelContext {
                connection,
                error_reporter,
                registry: Mutex::new(Registry {
                    handlers: vec![None],
                    free_ids: Vec::new(),
                }),
                refresh_requests: Mutex::new(Vec::new()),
                refresh_pending: AtomicBool::new(false),
                refresh,
            }
        })
    }

    /// Indicate that a call to `process_refresh_requests` is pending and will happen at
    /// some point in the near future.  This will prevent ping events from being sent to
    /// the presenter in order to trigger a refresh.
    fn set_refresh_pending(&self) {
        self.refresh_pending.store(true, Ordering::Release);
    }

    fn add_refresh_request(&self, target_id: ElementId, slot_name: &'static str) {
        let mut requests = self.refresh_requests.lock();
        match requests.iter_mut().find(|(id, _)| *id == target_id) {
            Some((_, slots)) => {
                if !slots.contains(&slot_name) {
                    slots.push(slot_name);
                }
            }
            None => requests.push((target_id, vec![slot_name])),
        }
    }

    /// The input handler registered for `id`, if it is still alive.  A registration
    /// whose handler has been dropped is reclaimed here.
    fn input_handler(&self, id: ElementId) -> Option<Arc<dyn ElementInputHandler>> {
        if id == TARGET_ID_ROOT {
            return None;
        }
        let mut registry = self.registry.lock();
        let slot = registry.handlers.get_mut(id as usize)?;
        let weak = slot.as_ref()?;
        match weak.upgrade() {
            Some(handler) => Some(handler),
            None => {
                *slot = None;
                registry.free_ids.push(id);
                None
            }
        }
    }

    /// Process any refresh requests that have been made since the last call to this
    /// method, completing the targeted slots (or the root) and sending new content to the
    /// presenter where it changed.
    fn process_refresh_requests(
        self: &Arc<Self>,
        root_site: &RootSite,
        update_sink: &mut dyn ElementPanelUpdateSink,
    ) {
        self.set_refresh_pending();
        let mut refresh_count = 0;
        loop {
            let requests = std::mem::take(&mut *self.refresh_requests.lock());
            if requests.is_empty() {
                break;
            }
            if refresh_count > 100 {
                self.error_reporter.report(
                    "Excessive refresh requests detected",
                    &PanelError(
                        "Interrupting refresh processing due to excessive re-triggering.".into(),
                    ),
                );
                break;
            }
            refresh_count += 1;
            for (target_id, slot_names) in requests {
                if target_id == TARGET_ID_ROOT {
                    if slot_names.contains(&SLOT_MAIN) {
                        let mut cx =
                            ElementCompletionContext::new(self.clone(), TARGET_ID_ROOT, SLOT_MAIN);
                        if root_site.complete(&mut cx) {
                            cx.updates_mut().set_element_slot(
                                TARGET_ID_ROOT,
                                SLOT_MAIN,
                                &mut SiteContent(&mut root_site.lock()),
                            );
                        }
                        cx.into_updates().replay_into(update_sink);
                    }
                } else if let Some(handler) = self.input_handler(target_id) {
                    handler.handle_content_refresh(update_sink, &slot_names);
                }
            }
        }
        self.refresh_pending.store(false, Ordering::Release);
        // A request that raced with the end of processing still needs a wake-up.
        if !self.refresh_requests.lock().is_empty()
            && !self.refresh_pending.swap(true, Ordering::AcqRel)
        {
            self.connection.ping(TARGET_ID_ROOT);
        }
    }
}

impl FlexObject for PanelContext {
    fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
        request.provide::<dyn ElementPanelContext>(self);
    }
}

impl BuildContext for PanelContext {
    fn refresh_proc(&self) -> RefreshProc {
        self.refresh.clone()
    }
    fn error_reporter(&self) -> &dyn ErrorReporter {
        &*self.error_reporter
    }
}

impl ElementPanelContext for PanelContext {
    fn close(&self) {
        self.connection.close();
    }

    fn ping(&self, target_id: ElementId) {
        self.connection.ping(target_id);
    }

    fn alloc_id(&self, input_handler: Weak<dyn ElementInputHandler>) -> ElementId {
        let mut registry = self.registry.lock();
        if let Some(id) = registry.free_ids.pop() {
            registry.handlers[id as usize] = Some(input_handler);
            id
        } else {
            let id = registry.handlers.len() as ElementId;
            registry.handlers.push(Some(input_handler));
            id
        }
    }

    fn free_id(&self, id: ElementId) {
        let mut registry = self.registry.lock();
        if id != TARGET_ID_ROOT
            && let Some(slot) = registry.handlers.get_mut(id as usize)
            && slot.take().is_some()
        {
            registry.free_ids.push(id);
        }
    }

    fn request_content_refresh(&self, target_id: ElementId, slot_name: &'static str) {
        self.add_refresh_request(target_id, slot_name);
        if !self.refresh_pending.swap(true, Ordering::AcqRel) {
            self.connection.ping(TARGET_ID_ROOT);
        }
    }
}
