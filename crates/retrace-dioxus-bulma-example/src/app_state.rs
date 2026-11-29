//! The app's shared state: [`AppState`], which the design system,
//! [`AppDS`](crate::design_system::AppDS), shares with the app's components.

use std::sync::Arc;

use retrace_core::RwObservable;

/// The root of the app's shared state.  It is made in
/// [`AppDS::new`](crate::design_system::AppDS::new), the app's composition root, and the
/// design system shares it with the components it makes.
///
/// Shared state is kept in observables, so that what is built from it is built again
/// when it changes.
pub struct AppState {
    /// The gallery page that is shown, by name.
    pub gallery_page: Arc<RwObservable<String>>,
}

impl AppState {
    /// Make the app's state, as it is when the app starts.
    pub fn new() -> Self {
        Self {
            gallery_page: RwObservable::new("".to_owned()),
        }
    }
}
