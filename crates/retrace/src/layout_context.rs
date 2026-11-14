//! The user-determined layout area that a build context is a part of.
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use crate::observables::Observable;

/// The size of a user-determined layout area, in the presenter's units.
///
/// See [`SizedLayoutContext`] for what the area is, and what it is for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutArea {
    /// The width of the area.
    pub width: f64,
    /// The height of the area.
    pub height: f64,
}

/// The layout context of a [`BuildContext`](crate::BuildContext) whose layout area is
/// known.
///
/// A `BuildContext` exposes a `&SizedLayoutContext` through its
/// [`FlexObject`](crate::FlexObject) (`InterfaceKey::<SizedLayoutContext>::get`) where
/// the presenter supports it.
///
/// Its [`layout_area`](Self::layout_area) is the user-determined layout area that the
/// build context is a part of: a window, say, or a pane whose size the user controls.
/// It is *not* the area available to the control being built, which depends on how
/// the presenter lays out that control and its siblings.  A build context generally
/// only has a layout area that differs from its parent context's when it is a child of
/// a pane with user-controlled sizing, although it may happen in similar contexts.
///
/// The layout area is used for determining responsive breakpoints: a build procedure
/// reads it, registering its build context's
/// [refresh listener](crate::BuildContext::refresh_listener) so that it is built again
/// when the area changes, and chooses what to build accordingly.
#[derive(Clone)]
pub struct SizedLayoutContext {
    /// The layout area that the build context is a part of.
    pub layout_area: Arc<dyn Observable<LayoutArea>>,
}
