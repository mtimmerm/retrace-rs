//! Button groups: a set of buttons, each identified by a key, presented together,
//! like the buttons of a toolbar.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::{
    ButtonComponent, ButtonControl, DisplayControl, ElementButtonComponent, SLOT_DESCRIPTION,
    SLOT_ICON, SLOT_LABEL,
};
use crate::core::{ChildPosition, MappedFragment};
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::protocol::SLOT_MAIN;

/// The control interface for a button group: a set of buttons, each identified by a
/// key, that the group presents together, like the buttons of a toolbar.
///
/// It is like a [`SelectionControl`](crate::SelectionControl), but its children are
/// buttons, which are clicked, rather than options, which hold values.
pub trait ButtonGroupControl: DisplayControl {
    /// Get the site of the button group label.
    fn label(&self) -> &dyn ChildPosition;

    /// Get the site of the button group's icon, if any.
    fn icon(&self) -> &dyn ChildPosition;

    /// Get a site for the group description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Add a button to the group, identified by `key`, and return its control
    /// interface, to fill it and to find out whether it was clicked.  The buttons are
    /// presented in the order they are added during the build; a button keeps its state
    /// and content from one build to the next when it is added with the same key.
    fn add(&self, key: &str) -> Arc<dyn ButtonControl>;
}

/// Every [`DelegateProvider`] whose delegate target is a `ButtonGroupControl` is a
/// `ButtonGroupControl` itself: the calls are forwarded to the target.
impl<T> ButtonGroupControl for T
where
    T: DelegateProvider,
    T::Target: ButtonGroupControl,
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
    fn add(&self, key: &str) -> Arc<dyn ButtonControl> {
        self.delegate_ref().add(key)
    }
}

impl ButtonGroupControl for InertControl {
    fn label(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn icon(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn description(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn add(&self, key: &str) -> Arc<dyn ButtonControl> {
        let _ = key;
        InertControl::arc()
    }
}

/// A button group component.
pub trait ButtonGroupComponent: Send + Sync {
    /// Use a button group.  Its buttons are added through the returned control.
    ///
    /// * `site`: where to put it.
    /// * `style`: the button group style, which its buttons have too.
    /// * `id`: the button group ID.
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonGroupControl>;
}

impl ButtonGroupComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonGroupControl> {
        let _ = (site, style, id);
        InertControl::arc()
    }
}

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementButtonGroupComponent`].
pub const IFACE_BUTTON_GROUP: &str = "button+";

/// The node of a button group element.  Its buttons are
/// [`button`](crate::IFACE_BUTTON) elements in its main slot, keyed by their keys, in
/// the group's style.
#[delegate_trait(ElementNodeImplDelegate)]
struct ButtonGroupNode {
    base: ElementNodeBase,
    /// The group's ID: the prefix of its buttons' IDs.
    id: String,
    /// The fragment of buttons in the main slot, for the build in progress.
    buttons: Mutex<Option<Arc<dyn MappedFragment>>>,
}

impl ElementNodeImpl for ButtonGroupNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl ButtonGroupNode {
    /// Start a build: the buttons are placed in a fresh mapped fragment, so that those
    /// not added again are archived.
    fn start_build(&self) {
        *self.buttons.lock() = Some(self.base.slot(SLOT_MAIN).mapped());
    }
}

impl ButtonGroupControl for ButtonGroupNode {
    fn label(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_LABEL)
    }
    fn icon(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_ICON)
    }
    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }

    /// Add the button as the next element in the main slot, reusing the one with the
    /// same key from the previous build.  A button's ID is the group's ID and the key,
    /// separated by a hyphen.
    fn add(&self, key: &str) -> Arc<dyn ButtonControl> {
        let buttons = self
            .buttons
            .lock()
            .get_or_insert_with(|| self.base.slot(SLOT_MAIN).mapped())
            .clone();
        let id = format!("{}-{}", self.id, key);
        ElementButtonComponent.at(buttons.next(key), self.base.style(), &id)
    }
}

/// The standard [`ButtonGroupComponent`]: a [`button+`](IFACE_BUTTON_GROUP) element
/// with `label`, `icon`, and `description` slots, and its buttons in the main slot.
/// The group's `id` isn't sent to the presenter: it identifies the group's node, and
/// prefixes its buttons' IDs.  Each button is a [`button`](crate::IFACE_BUTTON) element
/// in the group's style, keyed by its key; its `id` is the group's ID and the key,
/// separated by a hyphen.
///
/// A button left out of a build is archived, and comes back enabled and empty if it is
/// added again later.
pub struct ElementButtonGroupComponent;

impl ButtonGroupComponent for ElementButtonGroupComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonGroupControl> {
        let Some(node) = site.check(
            |old: &ButtonGroupNode| {
                if old.base.style() == style && old.id == id {
                    old.base.reset();
                    old.start_build();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ButtonGroupNode>| ButtonGroupNode {
                    base: ElementNodeBase::new(
                        ctx.clone(),
                        IFACE_BUTTON_GROUP,
                        style,
                        weak.clone(),
                    ),
                    id: id.to_owned(),
                    buttons: Mutex::new(None),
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
