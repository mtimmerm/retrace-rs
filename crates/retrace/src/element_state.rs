//! The state of an element node, shared by element nodes and the app root: its
//! properties, messages, and listeners, its slots, and the contexts its slots' content
//! is completed and built in.

use std::sync::{Arc, OnceLock};

use crate::core::{BuildContext, ChildPosition, CompletionContext, RootSite};
use crate::element::{ElementAppContext, SiteContent};
use crate::flex::{ErrorReporter, FlexObject, InterfaceKey, InterfaceRequest};
use crate::inerts::InertCallback;
use crate::observables::Listener;
use crate::prop_value::PropValue;
use crate::protocol::{ElementAppUpdateSink, ElementId};

//=============================================================================
// Contexts
//=============================================================================

/// The [`CompletionContext`] passed to [`Node::complete`]
/// for nodes inside an element slot (including the app root's).  It provides the
/// [`ElementAppUpdateSink`] of the current handler call by `get_mut`, and its child build
/// contexts refresh the slot it was created for.
pub struct ElementCompletionContext<'s> {
    build_ctx: Arc<dyn BuildContext>,
    target_id: ElementId,
    slot_name: &'static str,
    sink: &'s mut dyn ElementAppUpdateSink,
}

impl<'s> ElementCompletionContext<'s> {
    /// Create a completion context for completing the nodes in slot `slot_name` of
    /// element `target_id`, whose build context is `build_ctx`, sending updates to
    /// `sink`.
    pub fn new(
        build_ctx: Arc<dyn BuildContext>,
        target_id: ElementId,
        slot_name: &'static str,
        sink: &'s mut dyn ElementAppUpdateSink,
    ) -> Self {
        Self {
            build_ctx,
            target_id,
            slot_name,
            sink,
        }
    }
}

impl<'s> FlexObject for ElementCompletionContext<'s> {
    fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
        // An interface obtained through `InterfaceKey` must be a `'static` type, but the
        // presenter's sink is a trait object borrowed for the handler call.  The borrow
        // we hand out is still bounded by `'a`, the borrow of this context; only the
        // trait object's own lifetime bound is widened.
        //
        // SAFETY: the reference stays bounded by `'a`, which is within `'s`, the borrow
        // of the sink; and `ElementAppUpdateSink` has no method or supertrait through
        // which a `'static` bound could be exploited (nothing downcasts it or keeps it
        // beyond the borrow), so widening the bound cannot be observed unsoundly.
        let sink: &'a mut (dyn ElementAppUpdateSink + 'static) = unsafe {
            std::mem::transmute::<
                &'a mut (dyn ElementAppUpdateSink + 's),
                &'a mut (dyn ElementAppUpdateSink + 'static),
            >(&mut *self.sink)
        };
        request.provide_mut::<dyn ElementAppUpdateSink>(sink);
    }
}

impl CompletionContext for ElementCompletionContext<'_> {
    fn child_build_context(&self) -> Arc<dyn BuildContext> {
        Arc::new(ElementSlotBuildContext::new(
            self.build_ctx.clone(),
            self.target_id,
            self.slot_name,
        ))
    }
}

/// The build context of the nodes inside an element slot.  It forwards everything to
/// the app's context except the refresh listener, which requests a refresh of the
/// slot's content.
///
/// The listener is asked of the app context on demand, which returns the same one
/// while the element's ID is allocated.  Once the ID is freed, a context left over from
/// the element gets a disconnected listener, or the listener of whichever element the
/// ID has since been given to.
struct ElementSlotBuildContext {
    /// The app-level context (slot contexts are flattened rather than chained).
    parent: Arc<dyn BuildContext>,
    target_id: ElementId,
    slot_name: &'static str,
}

impl ElementSlotBuildContext {
    fn new(parent: Arc<dyn BuildContext>, target_id: ElementId, slot_name: &'static str) -> Self {
        // Flatten: if the parent is itself a slot context, use its parent.
        let parent = match InterfaceKey::<ElementSlotBuildContext>::get(&parent) {
            Some(slot_ctx) => slot_ctx.parent.clone(),
            None => parent,
        };
        Self {
            parent,
            target_id,
            slot_name,
        }
    }
}

impl FlexObject for ElementSlotBuildContext {
    fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
        request.provide::<ElementSlotBuildContext>(self);
        self.parent.provide(request);
    }
}

impl BuildContext for ElementSlotBuildContext {
    fn refresh_listener(&self) -> Arc<dyn Listener> {
        match InterfaceKey::<dyn ElementAppContext>::get(&self.parent) {
            Some(app) => app.get_refresh_listener(self.target_id, self.slot_name),
            None => InertCallback::arc(),
        }
    }
    fn error_reporter(&self) -> &dyn ErrorReporter {
        self.parent.error_reporter()
    }
}

// Listener flag bits, per event name.
/// Listener set this build iteration.
const LF_SET: u8 = 1;
/// Event received this build iteration.
const LF_RECEIVED: u8 = 2;
/// Reserved this build iteration.
const LF_RESERVED: u8 = 4;
/// Mask of the per-iteration bits.  This flags are shifted left by 3 bits
/// during `reset`, which moves them into the "last iteration" bits.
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

/// The mutable state of an element node, other than its slots.
pub(crate) struct ElementState {
    /// The element's ID in the presenter, once created.
    pub(crate) id: Option<ElementId>,
    /// Properties set since the last `complete`, in order, without duplicate names.
    props: Vec<(&'static str, PropValue<'static>)>,
    /// Messages sent since the last `complete`, in order, including every one with a
    /// repeated name.
    messages: Vec<(&'static str, PropValue<'static>)>,
    /// Listener flags per event name; see the `LF_*` constants.
    listener_flags: Vec<(&'static str, u8)>,
}

impl ElementState {
    pub(crate) fn new(id: Option<ElementId>) -> Self {
        ElementState {
            id,
            props: Vec::new(),
            messages: Vec::new(),
            listener_flags: Vec::new(),
        }
    }

    pub(crate) fn id(&self) -> Option<ElementId> {
        self.id
    }
    /// Check whether the element received the named event in the previous UI
    /// iteration, and listen for it: the default behaviour of
    /// [`ElementNodeImpl::has_event_impl`].
    pub fn has_event(&mut self, name: &'static str) -> bool {
        // Add the event to the listener set so that it will be monitored.
        if self.flags_mut(name).is_none() {
            self.listener_flags.push((name, 0));
        }
        let flags = self.flags_mut(name).expect("present or just pushed");
        let received = *flags & LF_RECEIVED_LAST != 0;
        *flags |= LF_SET;
        received
    }

    /// Check whether the element has received the named event since it was last
    /// reset: input that the *next* iteration will report through
    /// [`has_event`](Self::has_event).  Unlike `has_event`, this doesn't listen for
    /// the event.
    pub fn has_event_incoming(&mut self, name: &'static str) -> bool {
        if let Some(flags) = self.flags_mut(name) {
            (*flags & LF_RECEIVED) != 0
        } else {
            false
        }
    }

    pub(crate) fn reset(&mut self) {
        self.props.clear();
        for (_, flags) in &mut self.listener_flags {
            *flags = (*flags & LF_PERSISTENT) | ((*flags & LF_ITERATION) << 3);
        }
    }
    pub(crate) fn archive(&mut self) {
        self.props.clear();
        self.messages.clear();
        self.listener_flags.clear();
    }

    /// Record that the named event was received.  The name is matched against the
    /// listeners registered through [`has_event`](ElementControl::has_event); if the
    /// event is being listened for and this is the first time it has been received in
    /// this iteration, the listener's static name is returned and the UI that set the
    /// listener should be refreshed.  Otherwise `None`: the event is not listened for,
    /// or was already received.
    pub(crate) fn mark_event_received(&mut self, name: &str) -> Option<&'static str> {
        let (registered, flags) = self.listener_flags.iter_mut().find(|(n, _)| *n == name)?;
        if *flags & LF_RECEIVED == 0 && *flags & (LF_SET | LF_SET_LAST) != 0 {
            *flags |= LF_RECEIVED;
            Some(registered)
        } else {
            None
        }
    }

    /// Record a property to send, replacing any pending value with the same name.
    pub(crate) fn set_prop(&mut self, name: &'static str, value: PropValue<'_>) {
        if let Some((_, v)) = self.props.iter_mut().find(|(n, _)| *n == name) {
            v.set_value(&value);
        } else {
            self.props.push((name, value.to_static()));
        }
    }

    /// Send a message to the element when it is next completed: the default behaviour
    /// of [`ElementNodeImpl::send_message_impl`].  Unlike a property, a message never
    /// replaces an earlier one with the same name.
    pub(crate) fn send_message(&mut self, name: &'static str, value: PropValue<'_>) {
        self.messages.push((name, value.to_static()));
    }
    /// Send the pending properties and listener changes to `sink`, if there is one, or
    /// drop them.  The element's slots are completed after this, and its messages are
    /// sent last, with [`complete_messages`](Self::complete_messages), so that a
    /// message acts on the element as the rest of the update leaves it.
    pub fn complete(&mut self, sink: Option<&mut dyn ElementAppUpdateSink>) {
        let (props, listeners) = {
            let props = std::mem::take(&mut self.props);
            let mut changes = false;
            for (_, flags) in &mut self.listener_flags {
                if ((*flags ^ (*flags >> 6)) & LF_SET) != 0 {
                    // "set this iteration" differs from "set on element".
                    *flags ^= LF_ON_ELEMENT;
                    changes = true;
                }
            }
            let listeners: Option<Vec<&'static str>> = changes.then(|| {
                self.listener_flags
                    .iter()
                    .filter(|(_, flags)| flags & LF_SET != 0)
                    .map(|(name, _)| *name)
                    .collect()
            });
            (props, listeners)
        };

        if let Some(sink) = sink
            && let Some(id) = self.id
        {
            for (name, value) in &props {
                sink.set_element_prop(id, name, value);
            }
            if let Some(listeners) = &listeners {
                sink.set_element_listeners(id, listeners);
            }
        };
    }

    /// Send the pending messages to `sink`, if there is one, or drop them: the last part
    /// of completing the element, after [`complete`](Self::complete) and its slots.
    pub fn complete_messages(&mut self, sink: Option<&mut dyn ElementAppUpdateSink>) {
        let messages = std::mem::take(&mut self.messages);
        if let Some(sink) = sink
            && let Some(id) = self.id
        {
            for (name, value) in &messages {
                sink.send_element_message(id, name, value);
            }
        }
    }

    fn flags_mut(&mut self, name: &str) -> Option<&mut u8> {
        self.listener_flags
            .iter_mut()
            .find(|(n, _)| *n == name)
            .map(|(_, f)| f)
    }
}

/// The slots of an element node: an append-only singly linked list.
///
/// Very few elements have more than one slot, slots are never removed, and each slot is
/// boxed with its link set once, so no lock is needed to walk the list, and a slot's
/// position can be handed out for as long as the node lives.
pub(crate) struct ElementSlots {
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
    pub(crate) const fn new() -> Self {
        Self {
            head: OnceLock::new(),
        }
    }

    /// The slot named `name`, appended with a site in context `ctx` if it does not exist
    /// yet.
    pub(crate) fn get_or_add(
        &self,
        name: &'static str,
        ctx: &Arc<dyn BuildContext>,
    ) -> &dyn ChildPosition {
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
                return &slot.site;
            }
            link = &slot.next;
        }
    }

    /// The slots in creation order.
    fn iter(&self) -> impl Iterator<Item = &ElementSlot> {
        std::iter::successors(self.head.get(), |slot| slot.next.get()).map(|slot| &**slot)
    }

    /// Complete the element's slots (all of them, or only those named in `only`), and
    /// send the content of each to `sink` where it changed (or unconditionally, if
    /// `force`).
    pub(crate) fn complete(
        &self,
        ctx: &Arc<dyn BuildContext>,
        id: ElementId,
        only: Option<&[&'static str]>,
        force: bool,
        sink: Option<&mut dyn ElementAppUpdateSink>,
    ) {
        if let Some(sink) = sink {
            for slot in self.iter() {
                if only.is_some_and(|only| !only.contains(&slot.name)) {
                    continue;
                }
                let mut slot_cx =
                    ElementCompletionContext::new(ctx.clone(), id, slot.name, &mut *sink);
                if slot.site.complete(&mut slot_cx) || force {
                    sink.set_element_slot(id, slot.name, &mut SiteContent(&mut slot.site.lock()));
                }
            }
        }
    }
    pub(crate) fn archive(&self) {
        for slot in self.iter() {
            slot.site.archive();
        }
    }
}
