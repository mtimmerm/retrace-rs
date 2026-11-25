//! Buttons.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};

use super::{
    DisplayControl, MSG_FOCUS, PROP_ENABLED, PROP_ID, SLOT_BADGE, SLOT_DESCRIPTION, SLOT_ICON,
    SLOT_LABEL,
};
use crate::core::ChildPosition;
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::prop_value::PropValue;
use crate::protocol::INPUT_CLICK;

/// The control interface for a button.
pub trait ButtonControl: DisplayControl {
    /// Get the site of the button label.
    fn label(&self) -> &dyn ChildPosition;

    /// Get the site of the button's badge, if any.  Not all types of button can display
    /// this.
    fn badge(&self) -> &dyn ChildPosition;

    /// Get the site of the button's icon, if any.
    fn icon(&self) -> &dyn ChildPosition;

    /// Get a site for the button description to be used by assistive technologies.
    fn description(&self) -> &dyn ChildPosition;

    /// Was the button clicked?
    ///
    /// For common button styles, if this is not called, then the button will be
    /// disabled in the UI.
    fn is_clicked(&self) -> bool;

    /// Set the button to a specific enabled/disabled state.
    fn set_enabled(&self, enabled: bool);

    /// Try to take the input focus.
    ///
    /// In the element protocol, this sends a [`MSG_FOCUS`](crate::MSG_FOCUS) message to
    /// the button's element.
    fn take_focus(&self);
}

/// Every [`DelegateProvider`] whose delegate target is a `ButtonControl` is a `ButtonControl`
/// itself: the calls are forwarded to the target.
impl<T> ButtonControl for T
where
    T: DelegateProvider,
    T::Target: ButtonControl,
{
    #[inline]
    fn label(&self) -> &dyn ChildPosition {
        self.delegate_ref().label()
    }

    #[inline]
    fn badge(&self) -> &dyn ChildPosition {
        self.delegate_ref().badge()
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
    fn is_clicked(&self) -> bool {
        self.delegate_ref().is_clicked()
    }

    #[inline]
    fn set_enabled(&self, enabled: bool) {
        self.delegate_ref().set_enabled(enabled)
    }

    #[inline]
    fn take_focus(&self) {
        self.delegate_ref().take_focus()
    }
}

impl ButtonControl for InertControl {
    fn label(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn badge(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn icon(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn description(&self) -> &dyn ChildPosition {
        InertLocation::as_ref()
    }
    fn is_clicked(&self) -> bool {
        false
    }
    fn set_enabled(&self, enabled: bool) {
        let _ = enabled;
    }
    fn take_focus(&self) {}
}

/// A button component.
pub trait ButtonComponent: Send + Sync {
    /// Use a button.
    ///
    /// * `site`: where to put it.
    /// * `style`: the button style.
    /// * `id`: the button ID.
    fn at(&self, site: &dyn ChildPosition, style: &'static str, id: &str)
    -> Arc<dyn ButtonControl>;
}

impl ButtonComponent for InertComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonControl> {
        let _ = (site, style, id);
        InertControl::arc()
    }
}

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementButtonComponent`].
pub const IFACE_BUTTON: &str = "button";

/// The node of a button element.
#[delegate_trait(ElementNodeImplDelegate)]
struct ButtonNode {
    base: ElementNodeBase,
    id: String,
    enabled: AtomicBool,
}

impl ButtonNode {
    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        self.base.init_prop(PROP_ID, self.id.as_str().into());
        let enabled = self.enabled.load(Ordering::Relaxed);
        self.base.init_prop(PROP_ENABLED, enabled.into());
    }
}

impl ElementNodeImpl for ButtonNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl ButtonControl for ButtonNode {
    fn label(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_LABEL)
    }

    fn badge(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_BADGE)
    }

    fn icon(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_ICON)
    }

    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }

    fn is_clicked(&self) -> bool {
        // Asking for the event is also what enables the button.
        self.base.has_event(INPUT_CLICK)
    }

    fn set_enabled(&self, enabled: bool) {
        if self.enabled.swap(enabled, Ordering::Relaxed) != enabled {
            self.base.set_prop(PROP_ENABLED, enabled.into());
        }
    }

    fn take_focus(&self) {
        self.base.send_message(MSG_FOCUS, PropValue::Null)
    }
}

/// The standard [`ButtonComponent`]: a [`button`](IFACE_BUTTON) element with `id` and
/// `enabled` props; `label`, `badge`, `icon`, and `description` slots; and a `click`
/// event.
pub struct ElementButtonComponent;

impl ButtonComponent for ElementButtonComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonControl> {
        let Some(node) = site.check(
            |old: &ButtonNode| {
                if old.base.style() == style && old.id == id {
                    old.base.reset();
                    old.init_props();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ButtonNode>| ButtonNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_BUTTON, style, weak.clone()),
                    id: id.to_owned(),
                    enabled: AtomicBool::new(true),
                });
                node.init_props();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}
