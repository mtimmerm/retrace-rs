//! Container groups: a set of containers, each identified by a key, presented together,
//! like the panels of a tab group, or the sections of an accordion.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::{
    ContainerComponent, ContainerControl, DisplayControl, ElementContainerComponent,
    SLOT_DESCRIPTION, SLOT_ICON, SLOT_LABEL,
};
use crate::core::{ChildPosition, MappedFragment};
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::protocol::SLOT_MAIN;

/// The control interface for a container group: a set of containers, each identified
/// by a key, that the group presents together.  How depends on the style: a tab group
/// shows one at a time, an accordion lets the user expand each, and so on.
///
/// It is like a [`SelectionControl`](crate::SelectionControl), but its children are
/// containers, which hold content, rather than options, which hold values.
pub trait ContainerGroupControl: DisplayControl {
    /// Get the site of the container group label.
    fn label(&self) -> &dyn ChildPosition;

    /// Get the site of the container group's icon, if any.
    fn icon(&self) -> &dyn ChildPosition;

    /// Get a site for the group description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Add a container to the group, identified by `key`, and return its control
    /// interface, to fill it.  The containers are presented in the order they are added
    /// during the build; a container keeps its content from one build to the next when
    /// it is added with the same key.
    fn add(&self, key: &str) -> Arc<dyn ContainerControl>;
}

/// Every [`DelegateProvider`] whose delegate target is a `ContainerGroupControl` is a
/// `ContainerGroupControl` itself: the calls are forwarded to the target.
impl<T> ContainerGroupControl for T
where
    T: DelegateProvider,
    T::Target: ContainerGroupControl,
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
    fn add(&self, key: &str) -> Arc<dyn ContainerControl> {
        self.delegate_ref().add(key)
    }
}

impl ContainerGroupControl for InertControl {
    fn label(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn icon(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn description(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn add(&self, key: &str) -> Arc<dyn ContainerControl> {
        let _ = key;
        InertControl::arc()
    }
}

/// A container group component.
pub trait ContainerGroupComponent: Send + Sync {
    /// Use a container group.  Its containers are added through the returned control.
    ///
    /// * `site`: where to put it.
    /// * `style`: the container group style, which its containers have too.
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerGroupControl>;
}

impl ContainerGroupComponent for InertComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerGroupControl> {
        let _ = (site, style);
        InertControl::arc()
    }
}

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementContainerGroupComponent`].
pub const IFACE_CONTAINER_GROUP: &str = "container+";

/// The node of a container group element.  Its containers are
/// [`container`](crate::IFACE_CONTAINER) elements in its main slot, keyed by their keys,
/// in the group's style.
#[delegate_trait(ElementNodeImplDelegate)]
struct ContainerGroupNode {
    base: ElementNodeBase,
    /// The fragment of containers in the main slot, for the build in progress.
    containers: Mutex<Option<Arc<dyn MappedFragment>>>,
}

impl ElementNodeImpl for ContainerGroupNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl ContainerGroupNode {
    /// Start a build: the containers are placed in a fresh mapped fragment, so that those
    /// not added again are archived.
    fn start_build(&self) {
        *self.containers.lock() = Some(self.base.slot(SLOT_MAIN).mapped());
    }
}

impl ContainerGroupControl for ContainerGroupNode {
    fn label(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_LABEL)
    }
    fn icon(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_ICON)
    }
    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }

    /// Add the container as the next element in the main slot, reusing the one with the
    /// same key from the previous build.
    fn add(&self, key: &str) -> Arc<dyn ContainerControl> {
        let containers = self
            .containers
            .lock()
            .get_or_insert_with(|| self.base.slot(SLOT_MAIN).mapped())
            .clone();
        ElementContainerComponent.at(containers.next(key), self.base.style())
    }
}

/// The standard [`ContainerGroupComponent`]: a [`container+`](IFACE_CONTAINER_GROUP)
/// element with `label`, `icon`, and `description` slots, and its containers in the main
/// slot.  Each container is a [`container`](crate::IFACE_CONTAINER) element in the
/// group's style, keyed by its key.
///
/// The group presents the containers added during the build.  A container left out of
/// a build is archived, and comes back empty if it is added again later.
pub struct ElementContainerGroupComponent;

impl ContainerGroupComponent for ElementContainerGroupComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerGroupControl> {
        let Some(node) = site.check(
            |old: &ContainerGroupNode| {
                if old.base.style() == style {
                    old.base.reset();
                    old.start_build();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ContainerGroupNode>| ContainerGroupNode {
                    base: ElementNodeBase::new(
                        ctx.clone(),
                        IFACE_CONTAINER_GROUP,
                        style,
                        weak.clone(),
                    ),
                    containers: Mutex::new(None),
                });
                node.start_build();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}
