//! The app's design system: [`AppDS`], and the widgets that present its elements,
//! which [`register`] registers with the presenter.
//!
//! The widgets are *mapped*: their code, in `mapped`, is generated from their mappings,
//! in the crate's `mappings` folder, by the `generate_mapped` example.  Each widget
//! renders its elements as HTML elements, styled with Bulma, and installs the assets it
//! uses, like the parts of Bulma, with [`install_asset`], so that the app only includes
//! the parts of Bulma it needs.

// The mapped widgets define constants for all of their styles and properties, of which
// an app uses only some.
#[allow(dead_code, unused_imports)]
mod mapped;

mod components;

use std::sync::{Arc, Weak};

use dioxus::prelude::*;
use retrace_dioxus::DioxusAppRegistration;

#[allow(unused_imports)]
pub use mapped::*;

use retrace_core::{
    ComponentImpl, SiteRef, StandardDSComponents, StandardDSProvider, StandardDSProviderDelegate,
    StandardElementDS,
};

use crate::{app::AppInstance, app_state::AppState};

/// The app's design system: its composition root, which holds the app's shared state,
/// [`AppState`], and the components the app is built with.  Components are given it when they are made, so
/// the app needs no globals.
///
/// `#[delegate_trait(StandardDSProviderDelegate)]` is a promise to implement
/// [`StandardDSProvider`], which hands over the standard components, and in return
/// `AppDS` is a [`StandardDS`](retrace_core::StandardDS), with every standard component
/// as a method.
#[delegate_trait::delegate_trait(StandardDSProviderDelegate)]
pub struct AppDS {
    /// The standard element design system, whose components this one provides: its
    /// elements are shown by the widgets registered with the presenter.
    elements: StandardElementDS,

    /// The app's shared state, which the design system shares with the components that
    /// are given it.
    pub state: AppState,

    /// The design system itself, which [`arc`](Self::arc) gets for the component
    /// instances that its component functions make, which hold on to it.  It is owned
    /// by the `Arc` that [`new`](Self::new) makes.
    this_ref: Weak<AppDS>,
}

impl StandardDSProvider for AppDS {
    fn standard_components(&self) -> &StandardDSComponents {
        self.elements.standard_components()
    }
}

impl AppDS {
    /// Make the design system, and with it, the app's state: everything the app needs
    /// is made and wired together here.  `Arc::new_cyclic` lets the design system keep
    /// a reference to itself.
    pub fn new() -> Arc<Self> {
        Arc::new_cyclic(|this| Self {
            elements: StandardElementDS::new(),
            state: AppState::new(),
            this_ref: this.clone(),
        })
    }

    /// The `Arc` that owns the design system, for what holds on to it, like the
    /// component instances that its component functions make.
    pub fn arc(&self) -> Arc<Self> {
        self.this_ref.upgrade().expect("the design system is alive")
    }

    /// The app component: place the app's [`AppInstance`] at `site`, reusing the
    /// instance already there, and resetting it so that it is built again, or making a
    /// new one.
    pub fn app(&self, site: SiteRef) {
        site.reuse_or_set(
            |old: &AppInstance| old.base().reset(),
            |ctx| AppInstance::new(self.arc(), ctx),
        );
    }
}

/// Font Awesome Free's stylesheets and fonts, as a folder asset, which is served as it
/// is: each stylesheet finds its family's font by its path relative to it, in
/// `webfonts`.
const FONTAWESOME: Asset = asset!("/assets/fontawesome", AssetOptions::folder());

/// Register the app's widgets with the presenter, `registration`, and install what they
/// need: Bulma's base styles (its reset, and the styles of HTML's own elements) and its
/// themes (the CSS variables that its parts are styled with, in its light and dark
/// themes); Font Awesome Free's icon font, in each of its free families (`solid`,
/// `regular`, and `brands`), which Bulma's icons show; then each widget, which installs
/// the assets it uses; and then the app's own stylesheet, last, so that it can adjust
/// Bulma's styles.
pub fn register(registration: &mut dyn DioxusAppRegistration) {
    install_asset(registration, "bulma/base/_index.scss");
    install_asset(registration, "bulma/themes/_index.scss");
    install_asset(registration, "fontawesome/css/fontawesome.min.css");
    install_asset(registration, "fontawesome/css/solid.min.css");
    install_asset(registration, "fontawesome/css/regular.min.css");
    install_asset(registration, "fontawesome/css/brands.min.css");
    mapped::register(registration);
    install_asset(registration, "app.css");
}

/// Install the asset at `path` in the crate's `assets` folder, as in
/// `bulma/elements/button.scss`: a script, as an ES module, if its name ends with
/// `.js`, and otherwise a stylesheet (a Sass source is compiled into one).  The mapped
/// widgets install the assets they use, which their mappings' `install` lists name.
/// Installing an asset twice installs it once.
///
/// An asset's path must be written out, so each asset that is installed has its own
/// line here, but for the files in `fontawesome`, which is a [folder asset](FONTAWESOME)
/// whose files find each other by their relative paths.
///
/// # Panics
///
/// If the asset isn't one of those here: add it.
pub(crate) fn install_asset(registration: &mut dyn DioxusAppRegistration, path: &str) {
    let url = if let Some(file) = path.strip_prefix("fontawesome/") {
        format!("{FONTAWESOME}/{file}")
    } else {
        let asset = match path {
            "app.css" => asset!("/assets/app.css"),
            "link_button.scss" => asset!("/assets/link_button.scss"),
            "slider.scss" => asset!("/assets/slider.scss"),
            "bulma/base/_index.scss" => asset!("/assets/bulma/base/_index.scss"),
            "bulma/components/breadcrumb.scss" => {
                asset!("/assets/bulma/components/breadcrumb.scss")
            }
            "bulma/components/card.scss" => asset!("/assets/bulma/components/card.scss"),
            "bulma/components/menu.scss" => asset!("/assets/bulma/components/menu.scss"),
            "bulma/components/message.scss" => asset!("/assets/bulma/components/message.scss"),
            "bulma/components/modal.scss" => asset!("/assets/bulma/components/modal.scss"),
            "bulma/components/navbar.scss" => asset!("/assets/bulma/components/navbar.scss"),
            "bulma/components/pagination.scss" => {
                asset!("/assets/bulma/components/pagination.scss")
            }
            "bulma/components/panel.scss" => asset!("/assets/bulma/components/panel.scss"),
            "bulma/components/tabs.scss" => asset!("/assets/bulma/components/tabs.scss"),
            "bulma/elements/block.scss" => asset!("/assets/bulma/elements/block.scss"),
            "bulma/elements/box.scss" => asset!("/assets/bulma/elements/box.scss"),
            "bulma/elements/button.scss" => asset!("/assets/bulma/elements/button.scss"),
            "bulma/elements/content.scss" => asset!("/assets/bulma/elements/content.scss"),
            "bulma/elements/delete.scss" => asset!("/assets/bulma/elements/delete.scss"),
            "bulma/elements/icon.scss" => asset!("/assets/bulma/elements/icon.scss"),
            "bulma/elements/notification.scss" => {
                asset!("/assets/bulma/elements/notification.scss")
            }
            "bulma/elements/progress.scss" => asset!("/assets/bulma/elements/progress.scss"),
            "bulma/elements/tag.scss" => asset!("/assets/bulma/elements/tag.scss"),
            "bulma/elements/title.scss" => asset!("/assets/bulma/elements/title.scss"),
            "bulma/form/checkbox-radio.scss" => asset!("/assets/bulma/form/checkbox-radio.scss"),
            "bulma/form/input-textarea.scss" => asset!("/assets/bulma/form/input-textarea.scss"),
            "bulma/form/tools.scss" => asset!("/assets/bulma/form/tools.scss"),
            "bulma/grid/columns.scss" => asset!("/assets/bulma/grid/columns.scss"),
            "bulma/layout/container.scss" => asset!("/assets/bulma/layout/container.scss"),
            "bulma/layout/footer.scss" => asset!("/assets/bulma/layout/footer.scss"),
            "bulma/layout/hero.scss" => asset!("/assets/bulma/layout/hero.scss"),
            "bulma/layout/level.scss" => asset!("/assets/bulma/layout/level.scss"),
            "bulma/layout/media.scss" => asset!("/assets/bulma/layout/media.scss"),
            "bulma/layout/section.scss" => asset!("/assets/bulma/layout/section.scss"),
            "bulma/themes/_index.scss" => asset!("/assets/bulma/themes/_index.scss"),
            _ => panic!("no asset {path:?} in `install_asset`: add it"),
        };
        asset.to_string()
    };
    if path.ends_with(".js") {
        registration.install_script(&url, true);
    } else {
        registration.install_stylesheet(&url);
    }
}
