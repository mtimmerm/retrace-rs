//! The UI-independent core: contexts, nodes, sites, and the standard nodes.
//!
//! See the crate documentation for an overview.

use std::any::Any;
use std::collections::HashMap;
use std::error::Error;
use std::ops::Deref;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};

use parking_lot::{Mutex, MutexGuard};

use crate::flex::{ErrorReporter, FlexObject, InterfaceKey};
use crate::inerts::{InertCallback, InertContext, InertLocation};
use crate::observables::Listener;
use delegate_trait::DelegateProvider;

//=============================================================================
// Contexts
//=============================================================================

/// Build procedure context.
///
/// A Retrace UI is built from [`Node`] objects that are created by "component" objects
/// during a UI build procedure.
///
/// During a UI build procedure, one of these contexts is available to every node that
/// is used, via the [`ChildPosition`] that it's placed in ([`ChildPosition::context`]).
///
/// It provides a "refresh listener", which can be fired at any time in any thread to
/// request a rebuilding of the UI at that site.
///
/// This trait also extends [`FlexObject`], which nodes can query for well-known
/// interfaces implemented by specific kinds of rendering systems.  Because a build
/// context is shared, only shared ([`FlexObject::provide`]) interfaces are meaningful.
///
/// A build context is a shared-ownership object (`Arc<dyn BuildContext>`) that lives as
/// long as it is referenced, although it ceases to be relevant when the node that
/// provides it is removed from the UI.  A node will have the same build context
/// throughout its life.
///
/// Build procedures may run on different threads over the life of a UI, so a build
/// context must be `Send + Sync`; any mutable state it holds needs synchronization.
pub trait BuildContext: FlexObject + Send + Sync {
    /// Get a refresh listener that can be fired at any time in any thread to request
    /// a rebuilding of the UI.  This should rebuild the smallest possible portion of the
    /// UI that will cause the current build procedure to be re-executed.  Firing it
    /// schedules the rebuild rather than performing it synchronously.
    ///
    /// The same listener is returned every time, until it is disconnected
    /// ([`Listener::is_connected`] returns `false`), which it is when there is no longer
    /// anything for it to refresh; firing it does nothing after that.  So a listener
    /// can be compared with [`Arc::ptr_eq`], or kept in a set of listeners without
    /// being duplicated.
    fn refresh_listener(&self) -> Arc<dyn Listener>;

    /// Get the error reporter of the build context.  This reporter should be used to
    /// report build errors that are caught and not propagated.
    fn error_reporter(&self) -> &dyn ErrorReporter;

    /// Report an error to this context's [`error_reporter`](Self::error_reporter).
    ///
    /// This is the counterpart of `reportErrorToContext` in the TypeScript version.
    fn report_error(&self, context_message: &str, error: &dyn Error) {
        self.error_reporter().report(context_message, error);
    }
}

/// The inert build context: an [`InertContext`] never refreshes anything and discards
/// reported errors, with an [`InertCallback`] for both.  It is the context of the inert
/// [`ChildPosition`], [`InertLocation`].
impl BuildContext for InertContext {
    fn refresh_listener(&self) -> Arc<dyn Listener> {
        InertCallback::arc()
    }

    fn error_reporter(&self) -> &dyn ErrorReporter {
        InertCallback::as_ref()
    }
}

/// Node completion context.
///
/// The [`Node`] objects from which a UI is built have a [`complete`](Node::complete)
/// method that is expected to update the representation of the node in the presented
/// UI.  One of these contexts is passed to each call.
///
/// These are "borrowed" objects that can only be used during the `complete` call that
/// they're passed to; the borrow makes that impossible to get wrong.
///
/// The completion context extends [`FlexObject`], which nodes can query for well-known
/// interfaces implemented by specific kinds of rendering systems.  Sinks that a node
/// writes into are usually offered through [`FlexObject::provide_mut`], so nodes obtain
/// them with [`InterfaceKey::get_mut`].
pub trait CompletionContext: FlexObject {
    /// Get the build context that should be used for build procedures that execute
    /// during the current `complete` call.  Nodes with internal build procedures
    /// ("component" nodes) do this.
    ///
    /// The refresh listener of the returned build context should cause the current
    /// `complete` call to be re-executed.  This often requires a smaller amount of
    /// rebuilding than the node's own refresh listener.
    ///
    /// Even though a completion context is only valid during the `complete` call, a
    /// build context retrieved via this method is valid for all builds during the
    /// lifetime of the node.
    ///
    /// Note that a completion context may create a new build context each time this is
    /// called, but they are all equivalent.
    fn child_build_context(&self) -> Arc<dyn BuildContext>;
}

//=============================================================================
// Text content
//=============================================================================

/// A destination for text content, provided by render targets that can display text.
///
/// This is the standard interface that the standard text nodes obtain from the render
/// target in a [`Node::render`] call, with
/// `InterfaceKey::<dyn TextContentSink>::get_mut(target)`, to add their contents to the
/// UI.  If a render target doesn't provide this interface, then the standard text nodes
/// won't be rendered.
///
/// It is a sink that is written to, so it is requested with [`InterfaceKey::get_mut`]
/// and must be offered through [`FlexObject::provide_mut`].
pub trait TextContentSink {
    /// Append `text` to the content being rendered.
    fn add_text(&mut self, text: &str);
}

//=============================================================================
// Node
//=============================================================================

/// A Retrace UI is a tree of *nodes*.  Each node maintains the state for a component of
/// the user interface.
///
/// An active node is owned by the [`ChildPosition`] it occupies, and exists in at most one
/// position at a time.  It is held as an `Arc<dyn Node>` because other references to it may
/// exist, and may outlive its time in that position; those references are used to access or
/// modify the node's state, not to place it in the UI.  All of a node's methods take
/// `&self`; a node keeps its mutable state behind atomics or mutexes, and holds its
/// locks while it recurses into its children (see the [crate documentation](crate)).
///
/// During its life cycle, a node can transition through several primary states, driven
/// by calls to the methods in this trait, as well as an implementation-specific `reset`
/// method that isn't in this trait.  (`reset` is the name used in the "standard" nodes,
/// and in docs; it is the method a component calls on an existing node to reuse it, and
/// its parameters are up to the node type.)
///
/// These are the primary states of the node and allowable transitions:
///
/// - **BUILDING**: A node is building when it is newly created during a UI-building
///   procedure and is definitely being added to a [`ChildPosition`], intended to be part of
///   the UI, or if it was previously in the UI and is being reused by a build procedure
///   in a new UI iteration.
///   - The build procedure that created or reset the node may set properties or
///     contents of the node when it is in this state.
///   - A call to `reset` during build means that the build procedure that created or
///     reset the node completed, but the node didn't actually make it into the UI, and
///     now the node is being reused by the build process in a new iteration of the UI.
///     The node stays in the building state but its state is reset so that the caller
///     can set properties and contents anew.
///   - [`complete`](Self::complete) is called when the UI-building procedure is complete.
///     The node has the opportunity to materialize its parameters and contents, including
///     running the build procedures for child nodes if necessary.  The node transitions to
///     the COMPLETE state.  Any "old" child nodes that are not in the new iteration of the
///     UI may be archived and may be forgotten.
///   - [`render`](Self::render) is invalid.
///   - [`archive`](Self::archive) means that the build procedure that created or reset
///     the node completed, but the node didn't actually make it into the UI.  The node
///     transitions to the ARCHIVED state.
///
/// - **COMPLETE**: A node is complete when the build procedure that created or reused it
///   is done and it is ready to be rendered.  A node enters this state from the BUILDING
///   state when `complete` is called.
///   - A call to `reset` means that the node is being reused in the next iteration of
///     the UI, in the same or equivalent [`ChildPosition`] with the same build context.  It
///     transitions to the BUILDING state.
///   - `complete` may be called at any time if the representation of the node in the UI
///     may need to change.  A call to `complete` in the COMPLETE state is a "refresh",
///     which is typically a response to an input or other event.  The node remains in the
///     COMPLETE state.
///   - `render` may be called at any time to add the contents of the node to its parent
///     in the UI.  The node remains in the COMPLETE state.
///   - `archive` means that the node is being removed from the UI, but may be re-added
///     later.  It is typically called during the UI-building procedure for the next
///     iteration of the UI.  The node transitions to the ARCHIVED state.
///
/// - **ARCHIVED**: An archived node is not in the UI.  It may be remembered for reuse,
///   or it may be forgotten and dropped.  An archived node should hold nothing but
///   memory, since it is not guaranteed to receive any further lifecycle events (in
///   particular, it may simply be dropped; use `Drop` only for what must be released
///   even then).
///   - `reset` may be called by a build procedure to reuse the node in a new iteration
///     of the UI.  A node that is completed, archived, and later reset should behave as
///     if it was hidden and then revealed.  The values of input fields, etc., should
///     generally be preserved even though the node was removed from the UI.
///   - `complete` may be called to reuse a node in its existing state without
///     rebuilding it.
///   - `render` is invalid.
///   - `archive` has no effect.
///
/// Nodes in the BUILDING state may be classified by "newness":
/// - A node is OLD if it was reset from a COMPLETE state, i.e., if it is being updated
///   in the UI;
/// - A node is MOUNTING if it is not currently in the UI, so it will be added when it is
///   completed and rendered.  Some properties of a node will only need to be specified
///   when it is mounting, because they would otherwise be preserved by the UI presenter;
/// - A node is NEW if it is MOUNTING for the first time.  Input fields only need to be
///   set to their default values when a NEW node is completed, because default input
///   field values are expected to be preserved by `archive` and `reset`.
///
/// The `Node` trait, and many kinds of nodes, are independent of any particular UI
/// presentation system.
///
/// In order to be compatible with any specific UI system, a `Node` must implement
/// `complete` and `render` in a way that is compatible with that system.  These methods
/// get context objects that they can query for UI-specific interfaces.
///
/// `Node` requires [`Any`] so that components can recognize their own node type at a
/// position and reuse it (see `ChildPosition::reuse_or_set`), and `Send + Sync` so that
/// nodes can be reached from any thread.
pub trait Node: Any + Send + Sync {
    /// This is called to complete the UI-building process for a node that was started
    /// when the node was created or last reused in a UI.  This is called *before* any
    /// call to `render`.  It may be called any number of times if the node may need to
    /// be updated or refreshed.
    ///
    /// If this method returns `true`, it means that `render` must be called to
    /// (re)render the node in its container.  If it returns `false`, then the container
    /// *may* skip rendering the node if it still remembers the previous render results.
    /// The conditions under which it is appropriate to return `true` or `false` depend
    /// on the specific type of UI system being targeted.
    ///
    /// `cx` provides interfaces specific to the targeted UI system that can be used
    /// during the completion process.  It is borrowed for this call only.
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool;

    /// Render the completed contents of the node to the provided target.
    ///
    /// `target` provides the interfaces necessary to render contents of this node to
    /// the UI.  A generic container node will simply call `render` with the same target
    /// on all of its children.  Other nodes will need to get an interface to the
    /// targeted UI system that they can use to render (for example
    /// [`TextContentSink`]).
    fn render(&self, target: &mut dyn FlexObject);

    /// This method is called when a node that was previously used is unmounted and
    /// remembered for future use.
    fn archive(&self);
}

impl dyn Node {
    /// Is this node a `T`?
    pub fn is<T: Node>(&self) -> bool {
        let any: &dyn Any = self;
        any.is::<T>()
    }

    /// Borrow this node as a `T`, if it is one.
    pub fn downcast_ref<T: Node>(&self) -> Option<&T> {
        let any: &dyn Any = self;
        any.downcast_ref::<T>()
    }

    /// Convert a node reference into a reference to a `T`, if the node is one;
    /// otherwise hand the reference back.
    pub fn downcast_arc<T: Node>(self: Arc<Self>) -> Result<Arc<T>, Arc<dyn Node>> {
        if self.is::<T>() {
            let any: Arc<dyn Any + Send + Sync> = self;
            any.downcast::<T>()
                .map_err(|_| unreachable!("type was checked with `is`"))
        } else {
            Err(self)
        }
    }
}

//=============================================================================
// ChildPosition
//=============================================================================

/// A position in the UI where a node can be placed.  This is what a build procedure
/// works with: it is the type passed to a component's `at` method, and the type returned
/// when a container is asked for a child position.
///
/// Common implementations are [`NodeSite`], which owns a child node, and [`RootSite`],
/// which owns root nodes that stand on their own.  Container nodes provide positions for their
/// children without exposing anything else: the position a container returns from
/// [`Fragment::next`], [`MappedFragment::next`], or an element's slot accessor is a
/// [`CurrentChildPosition`] view of the container, whose methods delegate to the child
/// site that was most recently indicated by such a call (see [`HasCurrentChild`]).  A
/// position obtained from a container is therefore only meaningful until the next call
/// into that container.  Using it afterwards acts on the newly indicated child, and using
/// it before any child has been indicated does nothing: [`set_child`](Self::set_child) is
/// ignored and [`get_child`](Self::get_child) returns [`ChildPositionContents::None`].
///
/// The object-safe methods here are the primitives.  The convenient building methods
/// (`text`, `fragment`, `reuse_or_set`, and so on) are implemented once for
/// `dyn ChildPosition`, and are available on any `&dyn ChildPosition` as well as on a
/// [`RootSite`] or [`ComponentChildSite`](crate::ComponentChildSite).
/// [`reuse_or_set`](#method.reuse_or_set) is the proper way to put a node in a
/// position: it reuses the node already there when it can.
pub trait ChildPosition: Send + Sync {
    /// The build context of this position.  The context does not change during the
    /// lifetime of the position.
    fn context(&self) -> &Arc<dyn BuildContext>;

    /// Get what is currently at this position: its child node, if it has one, or
    /// [`Ignored`](ChildPositionContents::Ignored) if anything put here would be dropped.
    ///
    /// Components that need to fill a position should check the previous node to see
    /// if it can be reused or not.  If so, then they must reset it into the BUILDING
    /// state before it can be returned to a build procedure.
    /// [`reuse_or_set`](#method.reuse_or_set) does that, and is the proper way to put
    /// a node in a position.
    fn get_child(&self) -> ChildPositionContents;

    /// Set the child node that will be used at this position in the next iteration of
    /// the UI, or make the position blank with `None`.  When a component calls this
    /// during a build procedure, the node must be in the BUILDING state if it is to be
    /// reused in a build procedure.
    ///
    /// A node that is at a position may have `complete` (followed by `render`) and
    /// `archive` called on it at any time.
    ///
    /// If there is already a node at this position when this is called, then the
    /// previous node will be archived and released.  This happens *even if the new node
    /// is the same as the previous one*, so it's not usually a good idea to call this
    /// with the node that is already there.  Setting `None` on an empty position is not
    /// a change.
    ///
    /// A node must not be placed at a second position while it is at this one: the
    /// position's site becomes the node's owner.  Other references to the node (such as
    /// the `Arc` the caller keeps) are for accessing and modifying its state.
    ///
    /// [`reuse_or_set`](#method.reuse_or_set), which reuses the node already here when
    /// it can, is the proper way to put a node in a position; `blank` is the same as
    /// `set_child(None)`.
    fn set_child(&self, child: Option<Arc<dyn Node>>);
}

/// What is at a [`ChildPosition`]: see [`ChildPosition::get_child`].  `None` and `Some`
/// are like [`Option`]'s.
#[derive(Clone)]
pub enum ChildPositionContents {
    /// Content at the position is known to be ignored: a node set there would just be
    /// dropped.  Inert positions, like [`InertLocation`], are ignored.
    Ignored,
    /// The position is empty.
    None,
    /// The node at the position.
    Some(Arc<dyn Node>),
}

impl ChildPositionContents {
    /// The node at the position, if there is one.
    pub fn into_option(self) -> Option<Arc<dyn Node>> {
        match self {
            Self::Some(node) => Some(node),
            Self::Ignored | Self::None => None,
        }
    }

    /// Whether content at the position is known to be ignored.
    pub fn is_ignored(&self) -> bool {
        matches!(self, Self::Ignored)
    }
}

/// The contents of a position that isn't ignored: `Some` node, or `None`.
impl From<Option<Arc<dyn Node>>> for ChildPositionContents {
    fn from(node: Option<Arc<dyn Node>>) -> Self {
        match node {
            Some(node) => Self::Some(node),
            None => Self::None,
        }
    }
}

/// The inert position: an [`InertLocation`] keeps nothing.  Its content is
/// [ignored](ChildPositionContents::Ignored): a child set on it is dropped.  Its context
/// is the inert [`BuildContext`], [`InertContext`].  Controls that do nothing use it for their slots.
impl ChildPosition for InertLocation {
    fn context(&self) -> &Arc<dyn BuildContext> {
        static CONTEXT: LazyLock<Arc<dyn BuildContext>> = LazyLock::new(|| InertContext::arc());
        &CONTEXT
    }

    fn get_child(&self) -> ChildPositionContents {
        ChildPositionContents::Ignored
    }

    fn set_child(&self, child: Option<Arc<dyn Node>>) {
        drop(child);
    }
}

impl dyn ChildPosition + '_ {
    /// Make this position blank.
    ///
    /// Any node at the position will be archived and released.  This is
    /// `set_child(None)`.
    pub fn blank(&self) {
        self.set_child(None);
    }

    /// Reuse the node at this position if it is an `N` that `reuse` accepts, otherwise
    /// replace it with a new node made by `make`.
    ///
    /// This is the standard way for a component to install its node, and the proper way
    /// to put a node in a position.  `reuse` is called
    /// with the existing node if there is one of type `N`; it should reset the node into
    /// the BUILDING state and return `true`, or return `false` if the node cannot be
    /// reused (for example because it was created with incompatible construction-time
    /// parameters), in which case it is archived and released.  `make` receives the
    /// position's build context and is called only when a new node is needed; it may
    /// return the node by value or as an `Arc`.
    ///
    /// Neither closure is called while the position is locked, so they may use it.
    ///
    /// ```
    /// # use std::sync::Arc;
    /// # use std::sync::atomic::{AtomicBool, Ordering};
    /// # use parking_lot::Mutex;
    /// # use retrace::*;
    /// # use retrace::{FlexObject, InterfaceKey};
    /// struct Label { text: Mutex<String>, changed: AtomicBool }
    /// impl Label {
    ///     fn reset(&self, text: &str) {
    ///         let mut current = self.text.lock();
    ///         if *current != text {
    ///             current.clear();
    ///             current.push_str(text);
    ///             self.changed.store(true, Ordering::Relaxed);
    ///         }
    ///     }
    /// }
    /// impl Node for Label {
    ///     fn complete(&self, _cx: &mut dyn CompletionContext) -> bool {
    ///         self.changed.load(Ordering::Relaxed)
    ///     }
    ///     fn render(&self, target: &mut dyn FlexObject) {
    ///         if let Some(sink) = InterfaceKey::<dyn TextContentSink>::get_mut(target) {
    ///             sink.add_text(&self.text.lock());
    ///         }
    ///         self.changed.store(false, Ordering::Relaxed);
    ///     }
    ///     fn archive(&self) { self.changed.store(true, Ordering::Relaxed); }
    /// }
    ///
    /// /// A component: a node factory with no per-node state.
    /// struct LabelComponent;
    /// impl LabelComponent {
    ///     fn at(&self, position: &dyn ChildPosition, text: &str) -> Arc<Label> {
    ///         position.reuse_or_set(
    ///             |old: &Label| { old.reset(text); true },
    ///             |_ctx| Label { text: Mutex::new(text.to_owned()), changed: AtomicBool::new(true) },
    ///         )
    ///     }
    /// }
    /// ```
    pub fn reuse_or_set<N: Node, A: Into<Arc<N>>>(
        &self,
        reuse: impl FnOnce(&N) -> bool,
        make: impl FnOnce(&Arc<dyn BuildContext>) -> A,
    ) -> Arc<N> {
        self.reuse_or_make(self.get_child(), reuse, make)
    }

    /// Like [`reuse_or_set`](#method.reuse_or_set), but for a position whose content is
    /// [ignored](ChildPositionContents::Ignored), this returns `None`, and calls neither
    /// closure: filling an inert position is free.
    ///
    /// A component that returns a control interface can return an inert one instead:
    /// [`InertControl::arc()`](crate::InertControl::arc) implements every standard
    /// control interface, and [`InertLocation::arc()`] the fragments and positions.
    pub fn check<N: Node, A: Into<Arc<N>>>(
        &self,
        reuse: impl FnOnce(&N) -> bool,
        make: impl FnOnce(&Arc<dyn BuildContext>) -> A,
    ) -> Option<Arc<N>> {
        match self.get_child() {
            ChildPositionContents::Ignored => None,
            contents => Some(self.reuse_or_make(contents, reuse, make)),
        }
    }

    /// Reuse the node in `contents`, this position's, if it is an `N` that `reuse`
    /// accepts, or put a new node made by `make` here.  See
    /// [`reuse_or_set`](#method.reuse_or_set).
    fn reuse_or_make<N: Node, A: Into<Arc<N>>>(
        &self,
        contents: ChildPositionContents,
        reuse: impl FnOnce(&N) -> bool,
        make: impl FnOnce(&Arc<dyn BuildContext>) -> A,
    ) -> Arc<N> {
        if let ChildPositionContents::Some(old) = contents
            && let Ok(old) = old.downcast_arc::<N>()
            && reuse(&old)
        {
            return old;
        }
        let node: Arc<N> = make(self.context()).into();
        self.set_child(Some(node.clone()));
        node
    }

    /// Fill this position with text.
    ///
    /// Any previous node at this position will be archived and released unless it can
    /// be reused as a text node.  On a position whose content is
    /// [ignored](ChildPositionContents::Ignored), this does nothing.
    pub fn text(&self, text: &str) {
        self.check(
            |old: &TextNode| {
                old.reset(text);
                true
            },
            |_| TextNode::new(text),
        );
    }

    /// Set this position to a fragment node, which groups together 0 or more children.
    ///
    /// Any previous node at this position will be archived and released unless it can
    /// be reused as a fragment node.
    ///
    /// The returned handle exposes only the building interface of the fragment, not the
    /// lifecycle of the node behind it.  On a position whose content is
    /// [ignored](ChildPositionContents::Ignored), it is an inert fragment.
    pub fn fragment(&self) -> Arc<dyn Fragment> {
        let Some(node) = self.check(
            |old: &ListNode| {
                old.reset();
                true
            },
            |ctx| ListNode::new(ctx.clone()),
        ) else {
            return InertLocation::arc();
        };
        node
    }

    /// Set this position to a mapped fragment node, which groups together 0 or more
    /// children that are identified by name rather than position.
    ///
    /// Any previous node at this position will be archived and released unless it can
    /// be reused as a mapped fragment node.
    ///
    /// The returned handle exposes only the building interface of the fragment, not the
    /// lifecycle of the node behind it.  On a position whose content is
    /// [ignored](ChildPositionContents::Ignored), it is an inert fragment.
    pub fn mapped(&self) -> Arc<dyn MappedFragment> {
        let Some(node) = self.check(
            |old: &MapNode| {
                old.reset();
                true
            },
            |ctx| MapNode::new(ctx.clone()),
        ) else {
            return InertLocation::arc();
        };
        node
    }

    /// Set this position to a selection node, and select the child position for
    /// `value`.
    ///
    /// A selection node selects a child site based on a value.  A unique child site is
    /// selected for each distinct value that is used, and every child site that has ever
    /// been selected is remembered, so that a build that selects a previous value again
    /// finds its nodes intact (like switching back to a tab).  Use
    /// `select_weighted` to bound what is remembered.
    ///
    /// Any previous node at this position will be archived and released unless it can
    /// be reused as a selection node.
    ///
    /// The returned position is the selection node, delegating to the currently selected
    /// child site; it stays meaningful until the next selection at this position.  On a
    /// position whose content is [ignored](ChildPositionContents::Ignored), it is an
    /// inert position.
    pub fn select(&self, value: &str) -> Arc<dyn ChildPosition> {
        self.select_weighted(value, 0.0)
    }

    /// Set this position to a selection node, selecting the child position for
    /// `value`, and limit how many previously selected child sites are remembered.
    ///
    /// Each selected value is given a `weight`.  After a selection, the least recently
    /// used child sites are dropped until the sum of the remembered weights (including
    /// the current selection) is at most 1.0.  A weight of 0.0 (as used by
    /// `select`) therefore never causes anything to be dropped, and a
    /// weight of 1.0 remembers only the current selection.
    // TODO return &dyn ChildPosition
    pub fn select_weighted(&self, value: &str, weight: f64) -> Arc<dyn ChildPosition> {
        let Some(node) = self.check(
            |old: &SelectNode| {
                old.reset(value, weight);
                true
            },
            |ctx| SelectNode::new(ctx.clone(), value, weight),
        ) else {
            return InertLocation::arc();
        };
        CurrentChildPosition::into_position(node)
    }
}

//=============================================================================
// HasCurrentChild / CurrentChildPosition
//=============================================================================

/// Implemented by container nodes that keep a notion of a *current* child site: the one
/// most recently indicated to a build procedure (by [`Fragment::next`], for example).
///
/// This is the container's half of a [`ChildPosition`].  A container does not implement
/// `ChildPosition` itself, so that its control handle does not expose child placement;
/// instead it hands out a [`CurrentChildPosition`] view of itself, which forwards
/// [`ChildPosition::get_child`] and [`ChildPosition::set_child`] to these methods.
///
/// Before any child has been indicated, `get_current_child` should return `None` and
/// `set_current_child` should do nothing.
pub trait HasCurrentChild: Send + Sync {
    /// The build context of the container's children.
    fn context(&self) -> &Arc<dyn BuildContext>;

    /// The node at the current child site, if there is a current child and it holds a
    /// node.
    fn get_current_child(&self) -> Option<Arc<dyn Node>>;

    /// Set (or, with `None`, blank) the node at the current child site.  Ignored if no
    /// child is current.
    fn set_current_child(&self, child: Option<Arc<dyn Node>>);
}

/// A [`ChildPosition`] view of a container's current child.
///
/// This is a transparent, zero-cost wrapper around a [`HasCurrentChild`] container:
/// [`wrap`](Self::wrap) reinterprets a `&T` as a `&CurrentChildPosition<T>` and
/// [`into_position`](Self::into_position) reinterprets an `Arc<T>` as an
/// `Arc<dyn ChildPosition>`.  Containers use it to lend positions to build procedures
/// without exposing their own interface.
#[repr(transparent)]
pub struct CurrentChildPosition<T: HasCurrentChild>(T);

impl<T: HasCurrentChild> CurrentChildPosition<T> {
    /// View a container as the position of its current child.
    pub fn wrap(container: &T) -> &Self {
        // SAFETY: `CurrentChildPosition<T>` is `#[repr(transparent)]` over `T`, so the two
        // types have identical layout, and the shared borrow and its lifetime carry over
        // unchanged.
        unsafe { &*(container as *const T as *const Self) }
    }

    /// View a shared container as the position of its current child.
    pub fn wrap_arc(container: Arc<T>) -> Arc<Self> {
        // SAFETY: `CurrentChildPosition<T>` is `#[repr(transparent)]` over `T`, so it has
        // the same size and alignment, which is what `Arc::from_raw` requires of a pointer
        // obtained from `Arc<T>::into_raw`.  Ownership of the one strong count moves from
        // the input to the output.
        unsafe { Arc::from_raw(Arc::into_raw(container) as *const Self) }
    }

    /// Translate a shared container into a shared position for its current child.
    pub fn into_position(container: Arc<T>) -> Arc<dyn ChildPosition>
    where
        T: 'static,
    {
        Self::wrap_arc(container)
    }

    /// The wrapped container.
    pub fn container(&self) -> &T {
        &self.0
    }
}

impl<T: HasCurrentChild> ChildPosition for CurrentChildPosition<T> {
    fn context(&self) -> &Arc<dyn BuildContext> {
        self.0.context()
    }

    fn get_child(&self) -> ChildPositionContents {
        self.0.get_current_child().into()
    }

    fn set_child(&self, child: Option<Arc<dyn Node>>) {
        self.0.set_current_child(child)
    }
}

//=============================================================================
// NodeSite
//=============================================================================

/// A `NodeSite` is a "position" in the UI where a node occurs: the value that owns a
/// node.  Sites link child nodes to their parents.
///
/// A site is a plain value owned by the node that contains it, kept behind that node's
/// lock.  Containers never lend out their sites; a build procedure reaches a site through
/// the [`ChildPosition`] that the container implements, and the container delegates to
/// the site's [`get_child`](Self::get_child) and [`set_child`](Self::set_child).  A site
/// that is not inside a container (the root of a UI, or a site a component lends to its
/// caller) is wrapped in a [`RootSite`], which is the `ChildPosition` for it.
///
/// The lifecycle methods on this type, [`complete`](Self::complete),
/// [`render`](Self::render), and [`archive`](Self::archive), should be called when the
/// corresponding methods are called on the parent node that owns the site.  The site
/// tracks whether its node has changed since it was last rendered, so that a parent can
/// skip re-rendering unchanged children.
pub struct NodeSite {
    /// The build context shared by this site and everything built at it.
    ctx: Arc<dyn BuildContext>,
    /// Has the node been replaced, archived, or reported a change since the last render?
    node_changed: bool,
    /// The node at this site, if any.
    node: Option<Arc<dyn Node>>,
}

impl NodeSite {
    /// Create an empty site with the given build context.
    pub fn new(ctx: Arc<dyn BuildContext>) -> Self {
        Self {
            ctx,
            node_changed: true,
            node: None,
        }
    }

    /// The build context of this site.  It does not change during the lifetime of the
    /// site.
    pub fn context(&self) -> &Arc<dyn BuildContext> {
        &self.ctx
    }

    /// Get the child node that is currently at this site, or `None` if there isn't one.
    pub fn get_child(&self) -> Option<Arc<dyn Node>> {
        self.node.clone()
    }

    /// Set the child node at this site, or make the site blank with `None`.  A previous
    /// node is archived and released; setting `None` on an empty site is not a change.
    ///
    /// This is what a container's [`ChildPosition::set_child`] delegates to.
    pub fn set_child(&mut self, child: Option<Arc<dyn Node>>) {
        let placing = child.is_some();
        match std::mem::replace(&mut self.node, child) {
            Some(old) => {
                old.archive();
                self.node_changed = true;
            }
            None => self.node_changed |= placing,
        }
    }

    /// Complete the node at this site, if there is one.
    ///
    /// `cx` is passed to the [`complete`](Node::complete) method of the node.
    ///
    /// Returns `true` if the node is new or changed and should be rendered.
    pub fn complete(&mut self, cx: &mut dyn CompletionContext) -> bool {
        if let Some(node) = &self.node
            && node.complete(cx)
        {
            self.node_changed = true;
        }
        self.node_changed
    }

    /// Render the node at this site, if there is one, and mark the site as rendered.
    pub fn render(&mut self, target: &mut dyn FlexObject) {
        if let Some(node) = &self.node {
            node.render(target);
        }
        self.node_changed = false;
    }

    /// Archive the node at this site, if there is one.  The node is kept, and will be
    /// rendered again if the site is completed and rendered again.
    pub fn archive(&mut self) {
        if let Some(node) = &self.node {
            node.archive();
        }
        self.node_changed = true;
    }
}

//=============================================================================
// RootSite
//=============================================================================

/// A [`NodeSite`] that stands on its own rather than inside a container node: the site of
/// a UI root.
///
/// It is the [`ChildPosition`] for that site, so it can be handed to a build procedure,
/// and it carries the site's lifecycle methods so that its host can drive the subtree.
/// The site lives behind a mutex, which is held while the lifecycle methods recurse into
/// the subtree, like any container's lock.
pub struct RootSite {
    site: Mutex<NodeSite>,
}

impl RootSite {
    /// Create an empty root site with the given build context.
    pub fn new(ctx: Arc<dyn BuildContext>) -> Self {
        Self {
            site: Mutex::new(NodeSite::new(ctx)),
        }
    }

    /// Lock and borrow the site itself, for hosts that need more than the lifecycle
    /// methods (for example to render it into a presenter-specific target).
    pub fn lock(&self) -> MutexGuard<'_, NodeSite> {
        self.site.lock()
    }

    /// Complete the node at this site.  See [`NodeSite::complete`].
    pub fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        self.site.lock().complete(cx)
    }

    /// Render the node at this site.  See [`NodeSite::render`].
    pub fn render(&self, target: &mut dyn FlexObject) {
        self.site.lock().render(target);
    }

    /// Archive the node at this site.  See [`NodeSite::archive`].
    pub fn archive(&self) {
        self.site.lock().archive();
    }
}

impl ChildPosition for RootSite {
    #[inline]
    fn context(&self) -> &Arc<dyn BuildContext> {
        // SAFETY: the context of a `NodeSite` is set at construction and never written
        // again, and `NodeSite` offers no way to obtain a `&mut` to that field, so reading
        // it through the mutex's data pointer without taking the lock cannot race with a
        // holder of the lock.  The site is owned by `self`, so the reference is valid for
        // as long as `self` is borrowed.
        unsafe { (*self.site.data_ptr()).context() }
    }

    #[inline]
    fn get_child(&self) -> ChildPositionContents {
        self.site.lock().get_child().into()
    }

    #[inline]
    fn set_child(&self, child: Option<Arc<dyn Node>>) {
        self.site.lock().set_child(child);
    }
}

/// A root site can be used directly as a position, with all the building methods of
/// `dyn ChildPosition`.
impl Deref for RootSite {
    type Target = dyn ChildPosition + 'static;

    #[inline]
    fn deref(&self) -> &(dyn ChildPosition + 'static) {
        self
    }
}

//=============================================================================
// Fragments
//=============================================================================

/// This is the standard building interface for a sequence of nodes.
///
/// The fragment has a "current position" that starts at 0 in every iteration of the UI
/// and advances when [`next`](Self::next) is called to access the [`ChildPosition`] at
/// the current position.  Children are matched to the previous iteration by position, so
/// inserting a child in the middle of a fragment changes every child after it; use a
/// [`MappedFragment`] when children move around.
///
/// Build procedures receive fragments as `Arc<dyn Fragment>`, which deliberately hides
/// the lifecycle methods of the node that implements the fragment.
pub trait Fragment: Send + Sync {
    /// Advance the current position and get the [`ChildPosition`] for the child there.
    ///
    /// The returned position should be used to add a new node at the current position,
    /// or to reuse the old one.  It is a view of the fragment delegating to the child just
    /// indicated (see [`CurrentChildPosition`]), so it is only meaningful until the next
    /// call to `next`.
    fn next(&self) -> &dyn ChildPosition;
}

/// The inert fragment: every position of an [`InertLocation`] is itself, inert.
impl Fragment for InertLocation {
    fn next(&self) -> &dyn ChildPosition {
        self
    }
}

/// This is the standard building interface for a sequence of nodes identified by key.
///
/// Build procedures receive mapped fragments as `Arc<dyn MappedFragment>`, which
/// deliberately hides the lifecycle methods of the node that implements the fragment.
pub trait MappedFragment: Send + Sync {
    /// Get the [`ChildPosition`] for the given key.
    ///
    /// If the node sites within this fragment are rendered in sequence, they will be
    /// rendered in the order in which `next` was called.  The returned position is a view
    /// of the fragment delegating to the child just indicated (see
    /// [`CurrentChildPosition`]), so it is only meaningful until the next call to `next`.
    fn next(&self, key: &str) -> &dyn ChildPosition;
}

/// The inert mapped fragment: every position of an [`InertLocation`] is itself, inert.
impl MappedFragment for InertLocation {
    fn next(&self, key: &str) -> &dyn ChildPosition {
        let _ = key;
        self
    }
}

//=============================================================================
// TextNode
//=============================================================================

/// The standard node for a run of text.  Installed by `ChildPosition::text`.
///
/// It renders through the [`TextContentSink`] interface of the render target, and
/// reports a change only when its text actually differs from what was last rendered.
#[derive(Debug)]
pub struct TextNode {
    text: Mutex<String>,
    changed: AtomicBool,
}

impl TextNode {
    /// Create a new text node in the BUILDING state.
    pub fn new(text: &str) -> Self {
        Self {
            text: Mutex::new(text.to_owned()),
            changed: AtomicBool::new(true),
        }
    }

    /// Reuse this node with new text.  The node is marked changed only if the text
    /// differs from the current text.
    pub fn reset(&self, text: &str) {
        let mut current = self.text.lock();
        if *current != text {
            current.clear();
            current.push_str(text);
            self.changed.store(true, Ordering::Release);
        }
    }

    /// The current text.
    pub fn text(&self) -> String {
        self.text.lock().clone()
    }
}

impl Node for TextNode {
    fn complete(&self, _cx: &mut dyn CompletionContext) -> bool {
        self.changed.load(Ordering::Acquire)
    }

    fn render(&self, target: &mut dyn FlexObject) {
        if let Some(sink) = InterfaceKey::<dyn TextContentSink>::get_mut(target) {
            sink.add_text(&self.text.lock());
        }
        self.changed.store(false, Ordering::Release);
    }

    fn archive(&self) {
        self.changed.store(true, Ordering::Release);
    }
}

//=============================================================================
// ListNode
//=============================================================================

/// This is the standard [`Fragment`] implementation that is used by most parent nodes
/// to maintain their children.  It also implements [`Node`] and is used as the standard
/// node implementation for fragment positions (`ChildPosition::fragment`).
///
/// Children are kept in a `Vec` of sites.  Each build iteration walks the sites from
/// the start; sites beyond the last one used are archived and dropped at completion.
///
/// As a [`HasCurrentChild`] container, a list's current child is the one most recently
/// returned by [`next`](Fragment::next); before the first `next` of an iteration there is
/// none.
pub struct ListNode {
    /// The build context for this list, shared with every child site.
    ctx: Arc<dyn BuildContext>,
    state: Mutex<ListState>,
}

struct ListState {
    /// The current position: the number of children used so far in this iteration.  Set
    /// to 0 by `reset`.  The child indicated by the last `next` is `children[pos - 1]`.
    pos: usize,
    /// The length when last rendered, or `None` if it has not been rendered since it was
    /// created or archived.
    rendered_len: Option<usize>,
    /// The children of this list.
    children: Vec<NodeSite>,
}

impl ListState {
    /// The child indicated by the last `next`, if any.
    fn current_mut(&mut self) -> Option<&mut NodeSite> {
        self.pos
            .checked_sub(1)
            .and_then(|i| self.children.get_mut(i))
    }
}

impl ListNode {
    /// Create an empty list in the BUILDING state.
    pub fn new(ctx: Arc<dyn BuildContext>) -> Self {
        Self {
            ctx,
            state: Mutex::new(ListState {
                pos: 0,
                rendered_len: None,
                children: Vec::new(),
            }),
        }
    }

    /// Reuse this list in a new iteration of the UI: the current position returns to 0.
    pub fn reset(&self) {
        self.state.lock().pos = 0;
    }

    /// The number of children used so far in the current build iteration.
    pub fn len(&self) -> usize {
        self.state.lock().pos
    }

    /// Have no children been used in the current build iteration?
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Fragment for ListNode {
    fn next(&self) -> &dyn ChildPosition {
        let mut state = self.state.lock();
        if state.children.len() <= state.pos {
            state.children.push(NodeSite::new(self.ctx.clone()));
        }
        state.pos += 1;
        CurrentChildPosition::wrap(self)
    }
}

impl HasCurrentChild for ListNode {
    fn context(&self) -> &Arc<dyn BuildContext> {
        &self.ctx
    }

    fn get_current_child(&self) -> Option<Arc<dyn Node>> {
        self.state
            .lock()
            .current_mut()
            .and_then(|site| site.get_child())
    }

    fn set_current_child(&self, child: Option<Arc<dyn Node>>) {
        if let Some(site) = self.state.lock().current_mut() {
            site.set_child(child);
        }
    }
}

impl Node for ListNode {
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        let mut state = self.state.lock();
        let mut changed = false;
        // Children beyond the current position were not used in this iteration.
        let pos = state.pos;
        for mut site in state.children.drain(pos..) {
            site.archive();
            changed = true;
        }
        for child in &mut state.children {
            if child.complete(cx) {
                changed = true;
            }
        }
        changed || Some(state.pos) != state.rendered_len
    }

    fn render(&self, target: &mut dyn FlexObject) {
        let mut state = self.state.lock();
        state.rendered_len = Some(state.pos);
        for child in &mut state.children {
            child.render(target);
        }
    }

    fn archive(&self) {
        let mut state = self.state.lock();
        state.pos = 0;
        state.rendered_len = None;
        for child in &mut state.children {
            child.archive();
        }
    }
}

//=============================================================================
// SelectNode
//=============================================================================

/// One remembered alternative of a [`SelectNode`].
struct SelectEntry {
    value: String,
    weight: f64,
    site: NodeSite,
}

/// The node implementation that backs `ChildPosition::select`.
///
/// Alternatives are kept in most-recently-used order, with the current selection last.
/// Reselecting a remembered value moves it to the end and archives the previously
/// selected site; selecting a new value creates a site for it.  After each selection,
/// least recently used alternatives are forgotten while the total remembered weight
/// exceeds 1.0.
///
/// As a [`HasCurrentChild`] container, the node's current child is the currently
/// selected site; `select` hands out a [`CurrentChildPosition`] view of it.
struct SelectNode {
    ctx: Arc<dyn BuildContext>,
    /// Least recently used first; the current selection is the last element.  Never
    /// empty.
    use_order: Mutex<Vec<SelectEntry>>,
    /// Has the selection changed since the node was last rendered?
    value_changed: AtomicBool,
}

/// The selected site of a non-empty use order.
fn selected(use_order: &mut [SelectEntry]) -> &mut NodeSite {
    &mut use_order
        .last_mut()
        .expect("a select node always has a selected entry")
        .site
}

impl SelectNode {
    fn new(ctx: Arc<dyn BuildContext>, value: &str, weight: f64) -> Self {
        let site = NodeSite::new(ctx.clone());
        Self {
            ctx,
            use_order: Mutex::new(vec![SelectEntry {
                value: value.to_owned(),
                weight,
                site,
            }]),
            value_changed: AtomicBool::new(true),
        }
    }

    /// Reuse this node, selecting `value` with the given `weight`.
    fn reset(&self, value: &str, weight: f64) {
        let mut use_order = self.use_order.lock();
        let last = use_order.len() - 1;
        // Find the previous use of the given value.  Search in MRU-first order, since
        // we'll tend to get the same value used in adjacent builds.
        match use_order.iter().rposition(|e| e.value == value) {
            Some(i) => {
                use_order[i].weight = weight;
                if i != last {
                    // The value is not in the MRU position: archive the site that was
                    // selected and move the found entry to the MRU position.
                    self.value_changed.store(true, Ordering::Release);
                    use_order[last].site.archive();
                    let ent = use_order.remove(i);
                    use_order.push(ent);
                }
            }
            None => {
                self.value_changed.store(true, Ordering::Release);
                use_order[last].site.archive();
                use_order.push(SelectEntry {
                    value: value.to_owned(),
                    weight,
                    site: NodeSite::new(self.ctx.clone()),
                });
            }
        }

        // Forget old entries if we're remembering too much.
        let mut left = 1.0 - weight;
        for i in (0..use_order.len() - 1).rev() {
            left -= use_order[i].weight;
            if left < 0.0 {
                use_order.drain(..=i);
                break;
            }
        }
    }
}

impl HasCurrentChild for SelectNode {
    fn context(&self) -> &Arc<dyn BuildContext> {
        &self.ctx
    }

    fn get_current_child(&self) -> Option<Arc<dyn Node>> {
        selected(&mut self.use_order.lock()).get_child()
    }

    fn set_current_child(&self, child: Option<Arc<dyn Node>>) {
        selected(&mut self.use_order.lock()).set_child(child);
    }
}

impl Node for SelectNode {
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        selected(&mut self.use_order.lock()).complete(cx)
            || self.value_changed.load(Ordering::Acquire)
    }

    fn render(&self, target: &mut dyn FlexObject) {
        selected(&mut self.use_order.lock()).render(target);
        self.value_changed.store(false, Ordering::Release);
    }

    fn archive(&self) {
        selected(&mut self.use_order.lock()).archive();
    }
}

//=============================================================================
// MapNode
//=============================================================================

/// A child of a [`MapNode`].
struct MapEntry {
    /// Was this key used in the current build iteration?
    used: bool,
    site: NodeSite,
}

/// This is a generic [`MappedFragment`] implementation.  It is also the [`Node`]
/// implementation for mapped fragment positions (`ChildPosition::mapped`).
///
/// Children are stored by key, so a child keeps its node (and state) when the children
/// are reordered or others are inserted or removed.  Children are rendered in the order
/// their keys were used in the build iteration.  Keys that were not used in an iteration
/// are archived and dropped at completion.
///
/// As a [`HasCurrentChild`] container, a map's current child is the one most recently
/// returned by [`next`](MappedFragment::next); before the first `next` of an iteration
/// there is none.
pub struct MapNode {
    ctx: Arc<dyn BuildContext>,
    state: Mutex<MapState>,
}

struct MapState {
    /// The child site for each key.
    sites: HashMap<String, MapEntry>,
    /// The keys used in the current iteration, in order of use, followed by stale keys
    /// from the previous iteration that are truncated at completion.
    keys: Vec<String>,
    /// The current position in `keys`.  The child indicated by the last `next` is the
    /// one for `keys[key_pos - 1]`.
    key_pos: usize,
    /// The number of keys when last rendered, or `None` if not rendered since the key
    /// sequence changed.
    rendered_keys: Option<usize>,
}

impl MapState {
    /// The child indicated by the last `next`, if any.
    fn current_mut(&mut self) -> Option<&mut NodeSite> {
        let key = self.keys.get(self.key_pos.checked_sub(1)?)?;
        self.sites.get_mut(key).map(|entry| &mut entry.site)
    }
}

impl MapNode {
    /// Create an empty mapped fragment in the BUILDING state.
    pub fn new(ctx: Arc<dyn BuildContext>) -> Self {
        Self {
            ctx,
            state: Mutex::new(MapState {
                sites: HashMap::new(),
                keys: Vec::new(),
                key_pos: 0,
                rendered_keys: None,
            }),
        }
    }

    /// Reuse this fragment in a new iteration of the UI: the current position returns
    /// to 0 and every child is marked unused until [`next`](MappedFragment::next) is
    /// called with its key.
    pub fn reset(&self) {
        let mut state = self.state.lock();
        state.key_pos = 0;
        for entry in state.sites.values_mut() {
            entry.used = false;
        }
    }

    /// The number of keys used so far in the current build iteration.
    pub fn len(&self) -> usize {
        self.state.lock().key_pos
    }

    /// Have no keys been used in the current build iteration?
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl MappedFragment for MapNode {
    fn next(&self, key: &str) -> &dyn ChildPosition {
        let mut state = self.state.lock();
        // Record the key at the current position, noting whether the key sequence
        // differs from what was rendered.
        let pos = state.key_pos;
        match state.keys.get_mut(pos) {
            None => {
                state.keys.push(key.to_owned());
                state.rendered_keys = None;
            }
            Some(existing) => {
                if existing != key {
                    existing.clear();
                    existing.push_str(key);
                    state.rendered_keys = None;
                }
            }
        }
        state.key_pos += 1;

        // Find or create the site for the key.
        match state.sites.get_mut(key) {
            Some(entry) => entry.used = true,
            None => {
                state.sites.insert(
                    key.to_owned(),
                    MapEntry {
                        used: true,
                        site: NodeSite::new(self.ctx.clone()),
                    },
                );
            }
        }
        CurrentChildPosition::wrap(self)
    }
}

impl HasCurrentChild for MapNode {
    fn context(&self) -> &Arc<dyn BuildContext> {
        &self.ctx
    }

    fn get_current_child(&self) -> Option<Arc<dyn Node>> {
        self.state
            .lock()
            .current_mut()
            .and_then(|site| site.get_child())
    }

    fn set_current_child(&self, child: Option<Arc<dyn Node>>) {
        if let Some(site) = self.state.lock().current_mut() {
            site.set_child(child);
        }
    }
}

impl Node for MapNode {
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        let mut state = self.state.lock();
        let key_pos = state.key_pos;
        state.keys.truncate(key_pos);
        let mut changed = Some(state.keys.len()) != state.rendered_keys;
        // Archive and forget children whose keys were not used in this iteration.
        state.sites.retain(|_, entry| {
            if !entry.used {
                entry.site.archive();
            }
            entry.used
        });
        let MapState { sites, keys, .. } = &mut *state;
        for key in keys.iter() {
            if let Some(entry) = sites.get_mut(key)
                && entry.site.complete(cx)
            {
                changed = true;
            }
        }
        changed
    }

    fn render(&self, target: &mut dyn FlexObject) {
        let mut state = self.state.lock();
        let MapState {
            sites,
            keys,
            rendered_keys,
            ..
        } = &mut *state;
        for key in keys.iter() {
            if let Some(entry) = sites.get_mut(key) {
                entry.site.render(target);
            }
        }
        *rendered_keys = Some(keys.len());
    }

    fn archive(&self) {
        let mut state = self.state.lock();
        for entry in state.sites.values_mut() {
            entry.site.archive();
        }
    }
}

//=============================================================================
// Delegation support for node
//=============================================================================

/// Every [`DelegateProvider`] whose delegate target is a `Node` is a `Node` itself:
/// the lifecycle calls are forwarded to the target.  An implementation trait (such as
/// `ComponentImpl` or `ElementNodeImpl`) opts its types in by implementing `Node` for
/// the `dyn` provider trait that `#[delegate_trait(..)]` declares for it.
impl<T> Node for T
where
    T: DelegateProvider + Send + Sync + Any,
    T::Target: Node,
{
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        self.delegate_ref().complete(cx)
    }

    fn render(&self, target: &mut dyn FlexObject) {
        self.delegate_ref().render(target)
    }

    fn archive(&self) {
        self.delegate_ref().archive()
    }
}
