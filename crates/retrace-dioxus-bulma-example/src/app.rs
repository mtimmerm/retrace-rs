//! The app component: [`AppInstance`].

use std::sync::Arc;

use delegate_trait::delegate_trait;
use retrace_core::{
    BuildContext, BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate, SiteRef,
};

use crate::design_system::AppDS;

/// An instance of the app, which [`AppDS::app`] places: it holds the app's state that
/// belongs to it, and builds the app's UI.
///
/// `#[delegate_trait(ComponentImplDelegate)]` is a promise to implement
/// [`ComponentImpl`], whose [`base`](ComponentImpl::base) is the [`ComponentBase`] that
/// does the hard part of being a node, and in return the instance is a node: it can be
/// placed at a site, and is built again when what it read changes.
#[delegate_trait(ComponentImplDelegate)]
pub struct AppInstance {
    /// What makes the instance a node.
    base: ComponentBase,
    /// The design system, which the instance builds with.
    #[expect(dead_code, reason = "the app doesn't build with any components yet")]
    ds: Arc<AppDS>,
}

impl AppInstance {
    /// A new instance, which builds with the design system `ds`, in the build context
    /// `ctx` that it is made in.
    pub fn new(ds: Arc<AppDS>, ctx: &Arc<dyn BuildContext>) -> Self {
        Self {
            base: ComponentBase::new(ctx.clone()),
            ds,
        }
    }
}

impl ComponentImpl for AppInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, target: SiteRef) -> BuildResult {
        target.text("Lorem Ipsum");
        Ok(())
    }
}
