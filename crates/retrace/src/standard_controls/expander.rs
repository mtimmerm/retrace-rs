//! Expanders: content that the user shows and hides.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::{DisplayControl, PROP_ENABLED, PROP_EXPANDED, PROP_ID, SLOT_DESCRIPTION, SLOT_LABEL};
use crate::core::ChildPosition;
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::protocol::{INPUT_COLLAPSE, INPUT_EXPAND, SLOT_MAIN};

/// Control interface for expandable content.
pub trait ExpanderControl: DisplayControl {
    /// Get the site of the component's label area, which is displayed whether or not the
    /// content is visible.
    fn label(&self) -> &dyn ChildPosition;

    /// Get a site for the description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Get the site of the contents, whether or not they're shown.
    ///
    /// Note that you don't need to call this method if
    /// [`is_expanded`](Self::is_expanded) is false.  If `is_expanded` is false, and you
    /// don't call this method, then the current contents will be remembered.
    fn content(&self) -> &dyn ChildPosition;

    /// Set whether or not the content is displayed.
    fn set_expanded(&self, expanded: bool);

    /// Determine whether or not the content is displayed.
    fn is_expanded(&self) -> bool;

    /// Determine whether or not the user has expanded or collapsed the content.
    fn is_changed(&self) -> bool;

    /// Enable or disable expansion.
    fn set_enabled(&self, enabled: bool);
}

/// Every [`DelegateProvider`] whose delegate target is a `ExpanderControl` is a `ExpanderControl`
/// itself: the calls are forwarded to the target.
impl<T> ExpanderControl for T
where
    T: DelegateProvider,
    T::Target: ExpanderControl,
{
    #[inline]
    fn label(&self) -> &dyn ChildPosition {
        self.delegate_ref().label()
    }

    #[inline]
    fn description(&self) -> &dyn ChildPosition {
        self.delegate_ref().description()
    }

    #[inline]
    fn content(&self) -> &dyn ChildPosition {
        self.delegate_ref().content()
    }

    #[inline]
    fn set_expanded(&self, expanded: bool) {
        self.delegate_ref().set_expanded(expanded)
    }

    #[inline]
    fn is_expanded(&self) -> bool {
        self.delegate_ref().is_expanded()
    }

    #[inline]
    fn is_changed(&self) -> bool {
        self.delegate_ref().is_changed()
    }

    #[inline]
    fn set_enabled(&self, enabled: bool) {
        self.delegate_ref().set_enabled(enabled)
    }
}

impl ExpanderControl for InertControl {
    fn label(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn description(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn content(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn set_expanded(&self, expanded: bool) {
        let _ = expanded;
    }
    fn is_expanded(&self) -> bool {
        false
    }
    fn is_changed(&self) -> bool {
        false
    }
    fn set_enabled(&self, enabled: bool) {
        let _ = enabled;
    }
}

/// A component that can be toggled to display or hide its contents.
pub trait ExpanderComponent: Send + Sync {
    /// Use an expander component.
    ///
    /// * `site`: where to put it.
    /// * `style`: the style of expander component to use.
    /// * `id`: the ID of the expander component.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl>;
}

impl ExpanderComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl> {
        let _ = (site, style, id);
        InertControl::arc()
    }
}

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementExpanderComponent`].
pub const IFACE_EXPANDER: &str = "expander";

/// The mutable state of an expander node.
struct ExpanderState {
    expanded: bool,
    enabled: bool,
}

/// The node of an expander element.
#[delegate_trait(ElementNodeImplDelegate)]
pub(super) struct ExpanderNode {
    base: ElementNodeBase,
    id: String,
    state: Mutex<ExpanderState>,
}

impl ExpanderNode {
    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        let state = self.state.lock();
        self.base.init_prop(PROP_ID, self.id.as_str().into());
        self.base.init_prop(PROP_EXPANDED, state.expanded.into());
        self.base.init_prop(PROP_ENABLED, state.enabled.into());
    }

    /// Put an expander node at `site`: reuse the one there if it has the same `style`
    /// and `id`, resetting it and then calling `reused` with it, or make a new one.
    /// Returns `None`, calling nothing, if the site's content is ignored.
    pub(super) fn place(
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        reused: impl FnOnce(&ExpanderNode),
    ) -> Option<Arc<ExpanderNode>> {
        site.check(
            |old: &ExpanderNode| {
                if old.base.style() == style && old.id == id {
                    old.base.reset();
                    old.init_props();
                    reused(old);
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ExpanderNode>| ExpanderNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_EXPANDER, style, weak.clone()),
                    id: id.to_owned(),
                    state: Mutex::new(ExpanderState {
                        expanded: false,
                        enabled: true,
                    }),
                });
                node.init_props();
                node
            },
        )
    }

    /// Whether the user expanded the content since the last build, and it is still
    /// expanded.  The node must not have been reset since then.
    pub(super) fn just_expanded(&self) -> bool {
        self.state.lock().expanded && self.base.has_event_incoming(INPUT_EXPAND)
    }
}

impl ElementNodeImpl for ExpanderNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }

    /// The user expanded or collapsed the content.
    fn handle_input_event(&self, name: &str) {
        let expanded = match name {
            n if n == INPUT_EXPAND => Some(true),
            n if n == INPUT_COLLAPSE => Some(false),
            _ => None,
        };
        if let Some(expanded) = expanded {
            self.state.lock().expanded = expanded;
        }
        self.base().input_received(name);
    }
}

impl ExpanderControl for ExpanderNode {
    fn label(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_LABEL)
    }

    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }

    fn content(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_MAIN)
    }

    fn set_expanded(&self, expanded: bool) {
        let mut state = self.state.lock();
        if state.expanded != expanded {
            self.base.set_prop(PROP_EXPANDED, expanded.into());
            state.expanded = expanded;
        }
    }

    fn is_expanded(&self) -> bool {
        self.state.lock().expanded
    }

    fn is_changed(&self) -> bool {
        // Ask for both events every time, so that both stay listened for.
        let expanded = self.base.has_event(INPUT_EXPAND);
        let collapsed = self.base.has_event(INPUT_COLLAPSE);
        expanded || collapsed
    }

    fn set_enabled(&self, enabled: bool) {
        let mut state = self.state.lock();
        if state.enabled != enabled {
            self.base.set_prop(PROP_ENABLED, enabled.into());
            state.enabled = enabled;
        }
    }
}

/// The standard [`ExpanderComponent`]: an [`expander`](IFACE_EXPANDER) element with
/// `id`, `expanded`, and `enabled` props; `label` and `description` slots and the main
/// slot for its content;
/// and an `expandChange` event.
pub struct ElementExpanderComponent;

impl ExpanderComponent for ElementExpanderComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl> {
        let Some(node) = ExpanderNode::place(site, style, id, |_| {}) else {
            return InertControl::arc();
        };
        node
    }
}
