//! Containers: simple presentation components that display their children.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};

use super::DisplayControl;
use crate::core::ChildPosition;
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::protocol::SLOT_MAIN;

/// The control interface for a simple container component that displays its children.
pub trait ContainerControl: DisplayControl {
    /// Get the position of the container's contents.
    ///
    /// This may be an alias for one of the [slots](ContainerControl::slot), often the
    /// one named "" ([`SLOT_MAIN`](crate::SLOT_MAIN)), which is the convention used by
    /// the [element protocol](crate#the-element-protocol).
    ///
    /// The returned reference should be used immediately.  When another method is called that
    /// returns `&dyn ChildPosition`, it may return the same reference and just change the slot
    /// it refers to.
    fn content(&self) -> &dyn ChildPosition;

    /// Get a named [`ChildPosition`].
    ///
    /// Containers may have more than one place to put content, and this method provides access
    /// to all of the places that aren't [`ContainerControl::content`], like the title
    /// ([`SLOT_TITLE`](crate::SLOT_TITLE)).  You can put content in any slot you like, but a
    /// container will only render content in the slots that it knows about.  The UI
    /// developer is expected to know the capabilities of the presenter they are using, but
    /// the intermediate machinery is agnostic to those kinds of details.
    ///
    /// Presenters should generally export `&'static str` constants for slots that they support.
    ///
    /// The returned reference should be used immediately.  When another method is called that
    /// returns `&dyn ChildPosition`, it may return the same reference and just change the slot
    /// it refers to.
    fn slot(&self, name: &'static str) -> &dyn ChildPosition;
}

/// Every [`DelegateProvider`] whose delegate target is a `ContainerControl` is a `ContainerControl`
/// itself: the calls are forwarded to the target.
impl<T> ContainerControl for T
where
    T: DelegateProvider,
    T::Target: ContainerControl,
{
    #[inline]
    fn slot(&self, name: &'static str) -> &dyn ChildPosition {
        self.delegate_ref().slot(name)
    }

    #[inline]
    fn content(&self) -> &dyn ChildPosition {
        self.delegate_ref().content()
    }
}

impl ContainerControl for InertControl {
    fn slot(&self, _name: &'static str) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn content(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
}

/// A simple container component that displays its children.
pub trait ContainerComponent: Send + Sync {
    /// Use a container.
    ///
    /// * `site`: where to put it.
    /// * `style`: what style of container to use.
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerControl>;
}

impl ContainerComponent for InertComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerControl> {
        let _ = (site, style);
        InertControl::arc()
    }
}

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementContainerComponent`].
pub const IFACE_CONTAINER: &str = "container";

/// The node of a container element.
#[delegate_trait(ElementNodeImplDelegate)]
struct ContainerNode {
    base: ElementNodeBase,
}

impl ElementNodeImpl for ContainerNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl ContainerControl for ContainerNode {
    fn slot(&self, name: &'static str) -> &dyn ChildPosition {
        self.base.slot(name)
    }
    fn content(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_MAIN)
    }
}

/// The standard [`ContainerComponent`]: a [`container`](IFACE_CONTAINER) element, whose
/// content is its main slot, and whose [`slot`](ContainerControl::slot)s are its other
/// slots, like [`SLOT_TITLE`](crate::SLOT_TITLE).
pub struct ElementContainerComponent;

impl ContainerComponent for ElementContainerComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerControl> {
        let Some(node) = site.check(
            |old: &ContainerNode| {
                if old.base.style() == style {
                    old.base.reset();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<ContainerNode>| ContainerNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_CONTAINER, style, weak.clone()),
                })
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}
