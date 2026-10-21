//! Components.
//!
//! Components are application-defined units of reusable UI.
//!
//! There is no generic "component" type in Retrace, but the common pattern is that a
//! component is an *object* with an `at` method that installs an instance of the
//! component in a given [`ChildPosition`].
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
//!   [`ChildPosition`]s.
//! - A control interface that is returned when the component is used in a UI. The
//!   control interface is returned by the component's `at` method, and is usually a
//!   an `Arc<dyn ...>` reference to the node itself.
//!   Components that really offer no control interface should return nothing.
//!   The control interface is used by the build procedure that uses the component,
//!   to set properties and children.
//! - Often, some per-instance state.  This should also be stored in the node.
//! - A component struct that implements the component itself.  This is like a factory
//!   that populates [`ChildPosition`]s with instances of the component node.
//!
//! This module provides some common traits and types to facilitate component
//! development.  To implement a component using these facilities, define the component's
//! instance struct and implement [`ComponentInstance`] for it.  The struct must have a
//! [`ComponentDelegate`] that the `delegate` method returns.  A blanket implementation
//! of [`Node`] for all `ComponentInstance`s delegates to the delegate, and the delegate
//! will call the [`ComponentInstance`] methods as necessary.
//!
//! If the component's at method returns a control interface, it should be an `Arc` that
//! contains either the instance struct itself or a trait object that the instance struct
//! implements.

use std::error::Error;
use std::ops::Deref;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use parking_lot::{Mutex, MutexGuard};

use crate::core::{
    BuildContext, ChildPosition, CompletionContext, Node, NodeDelegate, NodeSite, RootSite,
};
use crate::flex::FlexObject;
use delegate_trait::DelegateRef;

/// The result of a component build procedure.
///
/// A build procedure that fails is reported to the build context's error reporter by
/// [`ComponentDelegate::complete`], and the component's subtree is left as the build
/// left it.
pub type BuildResult = Result<(), Box<dyn Error + Send + Sync>>;

//=============================================================================
// Encapsulated components
//=============================================================================

/// The trait for an "encapsulated" Retrace component.  This is a component that
/// requires no parameters and returns no control interface.
///
/// This type of component is often used to pass an encapsulated UI definition as a
/// parameter.  Any `Fn(&dyn ChildPosition)` closure is an `EncapsulatedComponent`.
pub trait EncapsulatedComponent {
    /// Install (or reuse) this component's node at `position`.
    fn at(&self, position: &dyn ChildPosition);
}

impl<F: Fn(&dyn ChildPosition)> EncapsulatedComponent for F {
    fn at(&self, position: &dyn ChildPosition) {
        self(position)
    }
}

//=============================================================================
// ComponentChildSite
//=============================================================================

/// This struct implements [`ChildPosition`] for a child of a Component.  Component
/// positions exposed by a component's control interface will typically be one of these.
///
/// It also implements [`EncapsulatedComponent`] so that a component can use it to place its
/// caller's content in its own build procedure.
///
/// IMPORTANT: A component MUST archive its child sites when it is archived.
pub struct ComponentChildSite {
    site: Mutex<NodeSite>,
}

impl ComponentChildSite {
    /// Create an empty site with the given build context.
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

impl ChildPosition for ComponentChildSite {
    fn context(&self) -> &Arc<dyn BuildContext> {
        // SAFETY: the context of a `NodeSite` is set at construction and never written
        // again, and `NodeSite` offers no way to obtain a `&mut` to that field, so reading
        // it through the mutex's data pointer without taking the lock cannot race with a
        // holder of the lock.  The site is owned by `self`, so the reference is valid for
        // as long as `self` is borrowed.
        unsafe { (*self.site.data_ptr()).context() }
    }

    fn get_child(&self) -> Option<Arc<dyn Node>> {
        self.site.lock().get_child()
    }

    fn set_child(&self, child: Option<Arc<dyn Node>>) {
        self.site.lock().set_child(child);
    }
}

/// A `ComponentChildSite` can be used directly as a child position, with all the building methods of
/// `dyn ChildPosition`.
impl Deref for ComponentChildSite {
    type Target = dyn ChildPosition + 'static;

    fn deref(&self) -> &(dyn ChildPosition + 'static) {
        self
    }
}

/// A [`ComponentChildSite`] owned by a component instance is how the component lets its caller
/// supply child content.  The component exposes the site to the caller's build procedure
/// (as a `&dyn ChildPosition`, which the site dereferences to), and uses it as an
/// `EncapsulatedComponent` in its own build procedure to place the caller's node at a
/// target position.  Note that the node can only be used in *one* target position per
/// build.  Undefined (but memory-safe) behaviour results if it is used in more.
///
/// The target site is the node's owner: it is where the node is active, completed, and
/// rendered.  The `ComponentChildSite` keeps a reference to the node on the caller's
/// behalf, so that the caller's build procedure can find, reset, and refill it on the
/// next iteration.
///
/// **Important:** the component must [archive](ComponentChildSite::archive) such a site
/// when its own node is archived.  [`ComponentInstance::archive`] is the natural place.
impl EncapsulatedComponent for ComponentChildSite {
    /// Place this site's node at `target`.
    ///
    /// If this site is empty, `target` is blanked.  If `target` already holds the same
    /// node, it is left alone; otherwise the node at `target` is replaced.
    fn at(&self, target: &dyn ChildPosition) {
        match self.get_child() {
            None => target.blank(),
            Some(node) => {
                let already_there = target
                    .get_child()
                    .is_some_and(|current| Arc::ptr_eq(&current, &node));
                if !already_there {
                    target.set_child(Some(node));
                }
            }
        }
    }
}

//=============================================================================
// ComponentInstance / ComponentDelegate
//=============================================================================

/// A mode selector used to select blanket implementations for components.
/// A component instance struct need to implement [`DelegateNode`] with this mode.
pub struct ComponentDelegateMode {}

/// An instance of a component: the struct that holds the component's per-instance state
/// and defines its build procedure.
///
/// The instance struct owns a [`ComponentDelegate`] and returns it from
/// [`delegate`](Self::delegate).  In exchange, every `ComponentInstance` is a [`Node`]
/// (through a blanket implementation) whose `complete`, `render`, and `archive` call the
/// corresponding methods of the delegate, which in turn runs [`build`](Self::build).
/// Because the instance struct is the node, a component's `at` method can return it as
/// an `Arc` of any user-defined control trait the struct implements.
///
/// Like every node, an instance is used through `&self`; state that changes between
/// builds needs interior mutability (atomics or mutexes).
///
/// ```
/// # use std::sync::Arc;
/// # use parking_lot::Mutex;
/// # use retrace::core::*;
/// # use retrace::components::*;
/// # use delegate_trait::delegate_trait;
/// #[delegate_trait(ComponentInstance)]
/// struct Greeting {
///     delegate: ComponentDelegate,
///     name: Mutex<String>,
/// }
/// impl ComponentInstance for Greeting {
///     fn delegate(&self) -> &ComponentDelegate {
///         &self.delegate
///     }
///     fn build(&self, target: &dyn ChildPosition) -> BuildResult {
///         target.text(&format!("Hello, {}!", self.name.lock()));
///         Ok(())
///     }
/// }
///
/// /// The component: a node factory with no per-node state.
/// struct GreetingComponent;
/// impl GreetingComponent {
///     fn at(&self, position: &dyn ChildPosition, name: &str) -> Arc<Greeting> {
///         position.reuse_or_set(
///             |old: &Greeting| {
///                 old.delegate().reset();
///                 *old.name.lock() = name.to_owned();
///                 true
///             },
///             |ctx| Greeting {
///                 delegate: ComponentDelegate::new(ctx.clone()),
///                 name: Mutex::new(name.to_owned()),
///             },
///         )
///     }
/// }
/// ```
pub trait ComponentInstance {
    /// The delegate that supplies this instance's node machinery.
    fn delegate(&self) -> &ComponentDelegate;

    /// The build procedure.  Fill `target` with the component's UI, reusing what is
    /// already there wherever possible.
    ///
    /// This is called from every [`Node::complete`] of the instance.
    fn build(&self, target: &dyn ChildPosition) -> BuildResult;

    /// Called when the instance is archived, after its internal site.  Instances that
    /// own [`ComponentChildSite`]s lent to their caller must archive them here.
    fn archive(&self) {}
}

impl NodeDelegate for DelegateRef<'_, dyn ComponentInstance> {
    fn complete(&self, cx: &mut dyn CompletionContext) -> bool {
        self.target.delegate().complete(self.target, cx)
    }

    fn render(&self, target: &mut dyn FlexObject) {
        self.target.delegate().render(self.target, target)
    }

    fn archive(&self) {
        self.target.delegate().archive(self.target)
    }
}

/// The node machinery of a component instance: the internal site the instance builds
/// into, and the BUILDING state flag.
///
/// A delegate is owned by a [`ComponentInstance`], which returns it from
/// [`ComponentInstance::delegate`].  Its [`complete`](Self::complete),
/// [`render`](Self::render), and [`archive`](Self::archive) are the instance's [`Node`]
/// methods, with the instance passed in so that `complete` can run the instance's build
/// procedure.  The internal site's build context is the one supplied by
/// [`CompletionContext::child_build_context`], whose refresh procedure re-completes
/// exactly this component's slot of the UI.
pub struct ComponentDelegate {
    /// The context of the position the instance was placed in.
    caller_ctx: Arc<dyn BuildContext>,
    /// The site the instance builds into.  Created on the first `complete`.
    internal: OnceLock<RootSite>,
    /// Is the instance in the BUILDING state (new or reset since the last `complete`)?
    building: AtomicBool,
}

impl ComponentDelegate {
    /// Create a delegate for a new instance in the BUILDING state.
    ///
    /// `ctx` is the context of the position the instance is being placed in.
    pub fn new(ctx: Arc<dyn BuildContext>) -> Self {
        Self {
            caller_ctx: ctx,
            internal: OnceLock::new(),
            building: AtomicBool::new(true),
        }
    }

    /// Reuse the instance in a new iteration of the UI.  A component's `at` method calls
    /// this when it reuses an existing instance.
    pub fn reset(&self) {
        self.building.store(true, Ordering::Release);
    }

    /// Is the instance in the BUILDING state, i.e. new or reset since it was last
    /// completed?  If this is `true` in [`ComponentInstance::build`], it means that there might
    /// have been changes to properties or children of the component instance since the previous build.
    pub fn is_building(&self) -> bool {
        self.building.load(Ordering::Acquire)
    }

    /// The context of the position the instance was placed in.
    pub fn context(&self) -> &Arc<dyn BuildContext> {
        &self.caller_ctx
    }

    /// [`Node::complete`] for `instance`: run its build procedure into the internal
    /// site, reporting a failed build to the site's context, then complete the site.
    pub fn complete(
        &self,
        instance: &dyn ComponentInstance,
        cx: &mut dyn CompletionContext,
    ) -> bool {
        let site = self
            .internal
            .get_or_init(|| RootSite::new(cx.child_build_context()));
        let build_result = instance.build(site);
        self.building.store(false, Ordering::Release);
        if let Err(error) = build_result {
            site.context()
                .report_error("Error building component", &*error);
        }
        site.complete(cx)
    }

    /// [`Node::render`] for `instance`: render the internal site.  The instance is not
    /// consulted, but is taken for uniformity with the other lifecycle methods.
    pub fn render(&self, _instance: &dyn ComponentInstance, target: &mut dyn FlexObject) {
        if let Some(site) = self.internal.get() {
            site.render(target);
        }
    }

    /// [`Node::archive`] for `instance`: archive the internal site, then call the
    /// instance's [`archive`](ComponentInstance::archive) hook.
    pub fn archive(&self, instance: &dyn ComponentInstance) {
        if let Some(site) = self.internal.get() {
            site.archive();
        }
        instance.archive();
    }
}
