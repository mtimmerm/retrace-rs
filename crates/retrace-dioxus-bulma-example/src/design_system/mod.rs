//! The app's design system: [`AppDS`], and the widgets that present its elements,
//! which [`register`] registers with the presenter.
//!
//! The widgets are *mapped*: their code, in `mapped`, is generated from their mappings,
//! in the crate's `mappings` folder, by the `generate_mapped` example.  Each widget
//! renders its elements as HTML elements, styled with Bulma, and installs the parts of
//! Bulma that it uses, with [`install_bulma`], so that the app only includes the parts
//! of Bulma it needs.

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

/// Bulma's base styles: its reset, and the styles of HTML's own elements.
const BULMA_BASE: Asset = asset!("/assets/bulma/base/_index.scss");

/// Bulma's themes: the CSS variables that its parts are styled with, in its light and
/// dark themes.
const BULMA_THEMES: Asset = asset!("/assets/bulma/themes/_index.scss");

/// The app's own stylesheet: the layout of its page, and the classes of the design
/// system's components, in Bulma's colors.
const APP_STYLESHEET: Asset = asset!("/assets/app.css");

/// Register the app's widgets with the presenter, `registration`, and install what they
/// need: Bulma's base styles and themes, then each widget, which installs the parts of
/// Bulma that it uses, and then the app's stylesheet, last, so that it can adjust
/// Bulma's styles.
pub fn register(registration: &mut dyn DioxusAppRegistration) {
    registration.install_stylesheet(&BULMA_BASE.to_string());
    registration.install_stylesheet(&BULMA_THEMES.to_string());
    mapped::register(registration);
    registration.install_stylesheet(&APP_STYLESHEET.to_string());
}

/// Install the part of Bulma named `name`, as in `elements/button`: its Sass source, in
/// `assets/bulma`, as a stylesheet.  The mapped widgets install the parts they use,
/// which are named in their mappings' `install` lists.
///
/// An asset's path must be written out, so each part that a widget uses has its own
/// line here.
///
/// # Panics
///
/// If the part isn't one of those here: add it.
pub(crate) fn install_bulma(registration: &mut dyn DioxusAppRegistration, name: &str) {
    let stylesheet = match name {
        "components/card" => asset!("/assets/bulma/components/card.scss"),
        "components/menu" => asset!("/assets/bulma/components/menu.scss"),
        "elements/button" => asset!("/assets/bulma/elements/button.scss"),
        "elements/title" => asset!("/assets/bulma/elements/title.scss"),
        "form/checkbox-radio" => asset!("/assets/bulma/form/checkbox-radio.scss"),
        "form/input-textarea" => asset!("/assets/bulma/form/input-textarea.scss"),
        "form/tools" => asset!("/assets/bulma/form/tools.scss"),
        _ => panic!("no Bulma part {name:?} in `install_bulma`: add it"),
    };
    registration.install_stylesheet(&stylesheet.to_string());
}
