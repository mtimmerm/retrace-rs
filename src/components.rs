//! Components.
//!
//! Components are application-defined units of reusable UI.
//!
//! There is no generic "component" type in Retrace, but the common pattern is that a
//! component is an *object* with an `at` method that installs an instance of the
//! component in a given [`NodeSite`].
//!
//! They are objects, rather than functions, so that you can use their constructors to
//! provide their dependencies in the most idiomatic way possible.
//!
//! You will therefore define components using structs, but it's important to remember
//! that they are node *factory* types, not node types, and they must not carry per-node
//! state.
//!
//! Even though there is no generic "component" type, there are traits for specific
//! types of components that follow this pattern (see [`EncapsulatedComponent`]).
//!
//! As part of its implementation, a component will have:
//! - A [`Node`] implementation that represents instances of the component in
//!   [`NodeSite`]s.
//! - A control interface that is returned when the component is used in a UI.
//!   Components that really offer no control interface should return nothing.  This
//!   interface is used by the build procedure that uses the component, to set properties
//!   and children.  It is usually the node itself, returned as an `Arc`.
//! - Often, some per-instance state.  This should also be stored in the node.
//! - A component struct that implements the component itself.  This is like a factory
//!   that populates [`NodeSite`]s with instances of the component node.
//!
//! This module provides some common traits and types to facilitate component
//! development.  Components are defined with build procedures in the same way that
//! root-level Retrace UIs are.  These procedures are the [`ComponentBody::build`]
//! method of a body type, and run during the [`Node::complete`] method of the
//! component's node, [`ComponentNode`].

use std::error::Error;
use std::sync::Arc;

use parking_lot::{Mutex, MutexGuard};

use crate::core::{BuildContext, CompletionContext, Node, NodePosition, NodeSite};
use crate::flex::FlexObject;

/// The result of a component build procedure.
///
/// A build procedure that fails is reported to the build context's error reporter by
/// [`ComponentNode`], and the component's subtree is left as the build left it.
pub type BuildResult = Result<(), Box<dyn Error + Send + Sync>>;

//=============================================================================
// Encapsulated components
//=============================================================================

/// The trait for an "encapsulated" Retrace component.  This is a component that
/// requires no parameters and returns no control interface.
///
/// This type of component is often used to pass an encapsulated UI definition as a
/// parameter.  Any `Fn(&dyn NodePosition)` closure is an `EncapsulatedComponent`.
pub trait EncapsulatedComponent {
    /// Install (or reuse) this component's node at `position`.
    fn at(&self, position: &dyn NodePosition);
}

impl<F: Fn(&dyn NodePosition)> EncapsulatedComponent for F {
    fn at(&self, position: &dyn NodePosition) {
        self(position)
    }
}

//=============================================================================
// ComponentChildSite
//=============================================================================

/// This type allows a component to provide sites for child components that can be
/// populated by its caller.  It holds a [`NodeSite`] that can be used by the calling
/// build procedure, and is an [`EncapsulatedComponent`] that the component can use in
/// its own build procedure to incorporate the child node into a target site.  Note that
/// the child node can only be used in *one* target site per build.  Undefined (but
/// memory-safe) behaviour results if it is used in more.
///
/// The target site is the node's owner: it is where the node is active, completed, and
/// rendered.  The child site keeps a reference to the node on the caller's behalf, so
/// that the caller's build procedure can find, reset, and refill it on the next
/// iteration.
///
/// **Important:** the component that owns a `ComponentChildSite` must call
/// [`archive`](Self::archive) on it when the corresponding component node is archived.
/// [`ComponentBody::archive`] is the natural place.
pub struct ComponentChildSite {
    site: NodeSite,
}

impl ComponentChildSite {
    /// Create an empty child site with the given build context (normally the context of
    /// the site the owning component node was placed in).
    pub fn new(ctx: Arc<dyn BuildContext>) -> Self {
        Self {
            site: NodeSite::new(ctx),
        }
    }

    /// The position for the caller's build procedure to fill.
    pub fn site(&self) -> &dyn NodePosition {
        &self.site
    }

    /// Archive the node in the child site.  Must be called when the owning component
    /// node is archived.
    pub fn archive(&self) {
        self.site.archive();
    }
}

impl EncapsulatedComponent for ComponentChildSite {
    /// Place the child site's node at `target`.
    ///
    /// If the child site is empty, `target` is blanked.  If `target` already holds the
    /// same node, it is left alone; otherwise the node at `target` is replaced.
    fn at(&self, target: &dyn NodePosition) {
        match self.site.node() {
            None => target.blank(),
            Some(node) => {
                let already_there = target
                    .node()
                    .is_some_and(|current| Arc::ptr_eq(&current, &node));
                if !already_there {
                    target.set_node(node);
                }
            }
        }
    }
}

//=============================================================================
// ComponentNode
//=============================================================================

/// The body of a component node: its per-instance state together with its build
/// procedure.  A body is wrapped in a [`ComponentNode`] to become a [`Node`].
///
/// The body is kept behind a mutex in the node, so its methods take `&mut self` and
/// callers reach it through [`ComponentNode::body`].
pub trait ComponentBody: Send + 'static {
    /// The build procedure.  Fill `target` with the component's UI, reusing what is
    /// already there wherever possible.
    ///
    /// This is called from every [`Node::complete`] of the component node.
    fn build(&mut self, target: &dyn NodePosition) -> BuildResult;

    /// Called when the component node is archived.  Bodies that own
    /// [`ComponentChildSite`]s must archive them here.
    fn archive(&mut self) {}
}

/// The standard [`Node`] implementation for components.
///
/// A component node owns a [`ComponentBody`] and an internal [`NodeSite`] into which the
/// body's build procedure builds on every completion.  The internal site's build
/// context is the one supplied by [`CompletionContext::child_build_context`], whose
/// refresh procedure re-completes exactly this component's slot of the UI.
///
/// The typical component `at` method looks like this:
///
/// ```
/// # use std::sync::Arc;
/// # use retrace::core::*;
/// # use retrace::components::*;
/// struct Greeting { name: String }
/// impl ComponentBody for Greeting {
///     fn build(&mut self, target: &dyn NodePosition) -> BuildResult {
///         target.text(&format!("Hello, {}!", self.name));
///         Ok(())
///     }
/// }
///
/// struct GreetingComponent;
/// impl GreetingComponent {
///     fn at(&self, position: &dyn NodePosition, name: &str) -> Arc<ComponentNode<Greeting>> {
///         position.reuse_or_set(
///             |old: &ComponentNode<Greeting>| {
///                 old.reset();
///                 let mut body = old.body();
///                 body.name.clear();
///                 body.name.push_str(name);
///                 true
///             },
///             |ctx| ComponentNode::new(ctx.clone(), Greeting { name: name.to_owned() }),
///         )
///     }
/// }
/// ```
pub struct ComponentNode<B> {
    /// The context of the site this node was placed in.
    caller_ctx: Arc<dyn BuildContext>,
    state: Mutex<ComponentState>,
    body: Mutex<B>,
}

struct ComponentState {
    /// The site the body builds into.  Created on the first `complete`.
    internal: Option<NodeSite>,
    /// Is the node in the BUILDING state (new or reset since the last `complete`)?
    building: bool,
}

impl<B> ComponentNode<B> {
    /// Create a component node in the BUILDING state.
    ///
    /// `ctx` is the context of the site the node is being placed in.
    pub fn new(ctx: Arc<dyn BuildContext>, body: B) -> Self {
        Self {
            caller_ctx: ctx,
            state: Mutex::new(ComponentState {
                internal: None,
                building: true,
            }),
            body: Mutex::new(body),
        }
    }

    /// Reuse this node in a new iteration of the UI.
    pub fn reset(&self) {
        self.state.lock().building = true;
    }

    /// Is the node in the BUILDING state, i.e. new or reset since it was last
    /// completed?
    pub fn is_building(&self) -> bool {
        self.state.lock().building
    }

    /// The context of the site this node was placed in.
    pub fn context(&self) -> &Arc<dyn BuildContext> {
        &self.caller_ctx
    }

    /// Lock and borrow the component's body, for example to set properties from the
    /// caller's build procedure.  Do not hold the guard across calls into the node.
    pub fn body(&self) -> MutexGuard<'_, B> {
        self.body.lock()
    }
}

impl<B: ComponentBody> Node for ComponentNode<B> {
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        let mut state = self.state.lock();
        state.building = false;
        let site = state
            .internal
            .get_or_insert_with(|| NodeSite::new(cx.child_build_context()));
        if let Err(error) = self.body.lock().build(&*site) {
            site.context()
                .report_error("Error building component", &*error);
        }
        site.complete(cx)
    }

    fn render(&self, target: &mut dyn FlexObject) {
        if let Some(site) = &self.state.lock().internal {
            site.render(target);
        }
    }

    fn archive(&self) {
        if let Some(site) = &self.state.lock().internal {
            site.archive();
        }
        self.body.lock().archive();
    }
}
