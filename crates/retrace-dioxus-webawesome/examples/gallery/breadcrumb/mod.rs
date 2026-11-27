//! Breadcrumbs: `<wa-breadcrumb>`, whose items are `<wa-breadcrumb-item>`s, in the
//! `button+` and `button` styles `breadcrumb`.
//!
//! The trail of folders down to the current one: clicking a folder in the trail goes
//! back up to it, and a button goes down into the next one.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use retrace_core::{
    BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate, EncapsulatedComponent,
    SiteRef, StandardDS, refresh_lock,
};
use retrace_dioxus_webawesome::BUTTON_GROUP_STYLE_BREADCRUMB;

use crate::common::GalleryDS;

/// The folders of the path, from the top: the trail shows as many of them as the
/// current folder is deep.
const FOLDERS: [&str; 5] = ["Home", "Documents", "Projects", "Retrace", "src"];

/// The breadcrumb demo: a factory that puts a [`BreadcrumbDemoInstance`] at a site,
/// which holds how deep the current folder is.
pub struct BreadcrumbDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl BreadcrumbDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for BreadcrumbDemo {
    /// Reuse the instance already at the site, with its state, or make a new one (see
    /// "Components are objects" in `common.rs`).
    fn at(&self, site: SiteRef) {
        site.reuse_or_set(
            |old: &BreadcrumbDemoInstance| {
                old.base.reset();
                true
            },
            |ctx| BreadcrumbDemoInstance {
                base: ComponentBase::new(ctx.clone()),
                ds: self.ds.clone(),
                depth: Mutex::new(3),
            },
        );
    }
}

/// An instance of the breadcrumb demo, at its site: a component node, with the state
/// that no control holds.
#[delegate_trait(ComponentImplDelegate)]
pub struct BreadcrumbDemoInstance {
    base: ComponentBase,
    ds: Arc<GalleryDS>,
    /// The demo's own state: how many of the [`FOLDERS`] deep the current folder is.
    depth: Mutex<usize>,
}

impl ComponentImpl for BreadcrumbDemoInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, site: SiteRef) -> BuildResult {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A breadcrumb is a button group: a trail of the levels down to where the user \
             is, each of which they can click to go back to it.",
        );
        let showcase = ds.section(column.next(), "The trail");
        // Reserve the trail's place: it is built after the button below it, which can
        // change how deep it goes ("Build order isn't render order").
        let place = showcase.next();
        let row = ds.row(showcase.next(), 8.0);
        let deeper = ds.sec_button(row.next(), "deeper", "Go deeper");

        let props = ds.section(column.next(), "Properties");
        let icon = ds.checkbox_field(props.next(), "icon", "Home icon", true);

        // Locking the depth with `refresh_lock` means that changing it asks for another
        // build, so anything built from the old depth is brought up to date ("Your own
        // state, and when to refresh").
        let mut depth = refresh_lock(&self.depth, site.context());
        deeper.set_enabled(*depth < FOLDERS.len());
        if deeper.is_clicked() && *depth < FOLDERS.len() {
            *depth.as_changed() += 1;
        }

        // The trail: a button for each folder down to the current one.  The buttons are
        // keyed by name, so going up drops the ones below, and going down adds one
        // ("Identity is the site").
        let trail = ds.button_group(place, BUTTON_GROUP_STYLE_BREADCRUMB, "path");
        trail.label().text("Folder");
        for (i, folder) in FOLDERS.iter().take(*depth).enumerate() {
            let item = trail.add(folder);
            item.label().text(folder);
            // A slot keeps its content, so an unwanted icon is blanked ("Slots keep
            // their content").
            if i == 0 && icon.value() == Some(true) {
                ds.icon(item.icon(), "house");
            } else {
                item.icon().blank();
            }
            // Asking is listening: the current folder's item is clicked too, but going
            // to where the user already is changes nothing.
            if item.is_clicked() && *depth != i + 1 {
                *depth.as_changed() = i + 1;
            }
        }
        ds.note(
            showcase.next(),
            &format!("Current folder: {}", FOLDERS[*depth - 1]),
        );
        Ok(())
    }
}
