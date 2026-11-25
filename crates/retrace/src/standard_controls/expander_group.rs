//! Expander groups: a set of expanders, each identified by a key, presented together,
//! like the sections of an accordion.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::expander::ExpanderNode;
use super::{DisplayControl, ExpanderControl, SLOT_DESCRIPTION, SLOT_ICON, SLOT_LABEL};
use crate::core::{ChildPosition, CompletionContext, MappedFragment};
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::protocol::SLOT_MAIN;

/// The control interface for an expander group: a set of expanders, each identified by
/// a key, that the group presents together, like the sections of an accordion.  The
/// user expands and collapses each; unless the group allows multiple expansions, at most
/// one at a time.
///
/// It is like a [`SelectionControl`](crate::SelectionControl), but its children are
/// expanders, whose state is whether they are expanded, rather than options.
pub trait ExpanderGroupControl: DisplayControl {
    /// Get the site of the expander group label.
    fn label(&self) -> &dyn ChildPosition;

    /// Get the site of the expander group's icon, if any.
    fn icon(&self) -> &dyn ChildPosition;

    /// Get a site for the group description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Add an expander to the group, identified by `key`, and return its control
    /// interface, to fill it and to get or set whether it is expanded.  The expanders
    /// are presented in the order they are added during the build; an expander keeps its
    /// state and content from one build to the next when it is added with the same key.
    /// A new expander is collapsed.
    fn add(&self, key: &str) -> Arc<dyn ExpanderControl>;
}

/// Every [`DelegateProvider`] whose delegate target is an `ExpanderGroupControl` is an
/// `ExpanderGroupControl` itself: the calls are forwarded to the target.
impl<T> ExpanderGroupControl for T
where
    T: DelegateProvider,
    T::Target: ExpanderGroupControl,
{
    #[inline]
    fn label(&self) -> &dyn ChildPosition {
        self.delegate_ref().label()
    }

    #[inline]
    fn icon(&self) -> &dyn ChildPosition {
        self.delegate_ref().icon()
    }

    #[inline]
    fn description(&self) -> &dyn ChildPosition {
        self.delegate_ref().description()
    }

    #[inline]
    fn add(&self, key: &str) -> Arc<dyn ExpanderControl> {
        self.delegate_ref().add(key)
    }
}

impl ExpanderGroupControl for InertControl {
    fn label(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn icon(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn description(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn add(&self, key: &str) -> Arc<dyn ExpanderControl> {
        let _ = key;
        InertControl::arc()
    }
}

/// An expander group component.
pub trait ExpanderGroupComponent: Send + Sync {
    /// Use an expander group.  Its expanders are added through the returned control.
    ///
    /// * `site`: where to put it.
    /// * `style`: the expander group style, which its expanders have too.
    /// * `id`: the expander group ID.
    /// * `multi`: whether more than one expander can be expanded at once.  If not,
    ///   expanding one collapses the one that was expanded before.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn ExpanderGroupControl>;
}

impl ExpanderGroupComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn ExpanderGroupControl> {
        let _ = (site, style, id, multi);
        InertControl::arc()
    }
}

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementExpanderGroupComponent`].
pub const IFACE_EXPANDER_GROUP: &str = "expander+";

/// The mutable state of an expander group node.
struct ExpanderGroupState {
    /// The expanders added during the build in progress, in order.  Each keeps its own
    /// expanded state.
    expander_list: Vec<Arc<ExpanderNode>>,
    /// The fragment of expanders in the main slot, for the build in progress.
    expanders: Option<Arc<dyn MappedFragment>>,
    /// In a group that allows only one expansion, the expander the user just expanded,
    /// if any: the others are collapsed as they are added in the build in progress.
    /// Cleared when the build is complete.
    prev_exclusive: Option<Arc<ExpanderNode>>,
}

/// The node of an expander group element.  Its expanders are
/// [`expander`](crate::IFACE_EXPANDER) elements in its main slot, keyed by their keys,
/// in the group's style.
#[delegate_trait(ElementNodeImplDelegate)]
struct ExpanderGroupNode {
    base: ElementNodeBase,
    /// The group's ID: the prefix of its expanders' IDs.
    id: String,
    state: Mutex<ExpanderGroupState>,
}

impl ElementNodeImpl for ExpanderGroupNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }

    /// Complete the element, then forget the expander the user expanded: it is only
    /// needed while the expanders are added.
    fn complete_impl(&self, cx: &mut dyn CompletionContext) -> bool {
        let ret = self.base().complete(cx);
        self.state.lock().prev_exclusive.take();
        ret
    }

    /// Archive the element, and let go of the expander the user expanded.
    fn archive_impl(&self) {
        self.base().archive();
        self.state.lock().prev_exclusive.take();
    }
}

impl ExpanderGroupNode {
    /// Start a build: the expanders are placed in a fresh mapped fragment, so that those
    /// not added again are archived.
    ///
    /// Unless the group allows `multi`ple expansions, find the expander the user just
    /// expanded, if any: the others are collapsed as they are added again.  The
    /// expanders from the last build haven't been reset yet, so input they received
    /// since then is still marked on them.  Expansions the application made are left
    /// alone.
    fn start_build(&self, multi: bool) {
        let mut st = self.state.lock();
        if !multi {
            st.prev_exclusive = st
                .expander_list
                .iter()
                .find(|expander| expander.just_expanded())
                .cloned();
        }
        st.expanders = Some(self.base.slot(SLOT_MAIN).mapped());
        st.expander_list.clear();
    }
}

impl ExpanderGroupControl for ExpanderGroupNode {
    fn label(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_LABEL)
    }
    fn icon(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_ICON)
    }
    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }

    /// Add the expander as the next element in the main slot, reusing the one with the
    /// same key from the previous build.  An expander's ID is the group's ID and the
    /// key, separated by a hyphen.
    fn add(&self, key: &str) -> Arc<dyn ExpanderControl> {
        let (expanders, prev_exclusive) = {
            let mut st = self.state.lock();
            (
                st.expanders
                    .get_or_insert_with(|| self.base.slot(SLOT_MAIN).mapped())
                    .clone(),
                st.prev_exclusive.clone(),
            )
        };
        let id = format!("{}-{}", self.id, key);
        let Some(node) = ExpanderNode::place(expanders.next(key), self.base.style(), &id, |old| {
            // The user expanded another expander in a group that allows only one.
            if let Some(pex) = prev_exclusive
                && !std::ptr::eq(pex.as_ref(), old)
                && old.is_expanded()
            {
                old.set_expanded(false);
            }
        }) else {
            return InertControl::arc();
        };
        self.state.lock().expander_list.push(node.clone());
        node
    }
}

/// The standard [`ExpanderGroupComponent`]: an [`expander+`](IFACE_EXPANDER_GROUP)
/// element with `label`, `icon`, and `description` slots, and its expanders in the main
/// slot.  The group's `id` isn't sent to the presenter: it identifies the group's node,
/// and prefixes its expanders' IDs.  Each expander is an
/// [`expander`](crate::IFACE_EXPANDER) element in the group's style, keyed by its key;
/// its `id` is the group's ID and the key, separated by a hyphen.
///
/// An expander left out of a build is archived, and comes back collapsed and empty if
/// it is added again later.
pub struct ElementExpanderGroupComponent;

impl ExpanderGroupComponent for ElementExpanderGroupComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn ExpanderGroupControl> {
        let Some(node) = site.check(
            |old: &ExpanderGroupNode| {
                if old.base.style() == style && old.id == id {
                    old.base.reset();
                    old.start_build(multi);
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ExpanderGroupNode>| ExpanderGroupNode {
                    base: ElementNodeBase::new(
                        ctx.clone(),
                        IFACE_EXPANDER_GROUP,
                        style,
                        weak.clone(),
                    ),
                    id: id.to_owned(),
                    state: Mutex::new(ExpanderGroupState {
                        expander_list: Vec::new(),
                        expanders: None,
                        prev_exclusive: None,
                    }),
                });
                node.start_build(multi);
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}
