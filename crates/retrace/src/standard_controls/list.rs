//! Lists: sequences of items.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use super::common::display_only;
use crate::core::{ChildPosition, Fragment};
use crate::element::ElementControl;
use crate::inerts::{InertComponent, InertLocation};
use crate::protocol::SLOT_MAIN;

/// A sequential list component.
pub trait ListComponent: Send + Sync {
    /// Use a sequential list.
    ///
    /// Use the returned fragment to add each list item in turn.
    ///
    /// * `site`: where to put it.
    /// * `style`: the style of list to use.
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment>;
}

impl ListComponent for InertComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment> {
        let _ = (site, style);
        InertLocation::arc()
    }
}

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementListComponent`].
pub const IFACE_LIST: &str = "list";

/// The standard [`ListComponent`]: a [`list`](IFACE_LIST) element whose style
/// determines the list presentation (ordered, unordered, etc.) and whose main slot holds
/// the items.
// TODO wrap items
pub struct ElementListComponent;

impl ListComponent for ElementListComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment> {
        let Some(node) = display_only(site, IFACE_LIST, style) else {
            return InertLocation::arc();
        };
        node.slot(SLOT_MAIN).fragment()
    }
}
