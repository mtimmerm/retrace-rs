//! The `button` interface: `primary`, `secondary`, `bare`, and `link`.
//!
//! Shows the four styles with the same content, counts their clicks, and lets the
//! content and properties be changed.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use retrace::components::{
    BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate, EncapsulatedComponent,
};
use retrace::core::ChildPosition;
use retrace::mutex_refresh::refresh_lock;
use retrace::standard_controls::{DisplayControlExt, StandardDS};

use crate::common::GalleryDS;

const STYLES: [&str; 4] = ["primary", "secondary", "bare", "link"];

/// The button demo: a factory that puts a [`ButtonDemoInstance`] at a site.
/// The factory is shared, so the demo's own state belongs to the instance, which
/// lives at the site.
pub struct ButtonDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl ButtonDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ButtonDemo {
    /// Reuse the instance already at the site, or make a new one.
    ///
    /// This factory is shared, so it can't hold the demo's state: the instance it puts
    /// at the site does, and lives as long as the site keeps it (see "Components are
    /// objects" in `common.rs`).  `reuse_or_set` is how a site keeps what is already
    /// there ("Sites, not a virtual DOM").
    fn at(&self, site: &dyn ChildPosition) {
        site.reuse_or_set(
            |old: &ButtonDemoInstance| {
                // The same kind of node is already here: keep it, with its state, and
                // mark it to be built again.
                old.base.reset();
                true
            },
            |ctx| ButtonDemoInstance {
                base: ComponentBase::new(ctx.clone()),
                ds: self.ds.clone(),
                clicks: Mutex::new([0; 4]),
            },
        );
    }
}

/// An instance of the button demo, at its site: a component node, with the state
/// that no control holds.
#[delegate_trait(ComponentImplDelegate)]
pub struct ButtonDemoInstance {
    base: ComponentBase,
    ds: Arc<GalleryDS>,
    /// The demo's own state: how often each style's button was clicked.  No control
    /// holds that, so the demo has to.
    clicks: Mutex<[usize; 4]>,
}

impl ComponentImpl for ButtonDemoInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    /// Build the demo into the instance's own site.
    fn build(&self, site: &dyn ChildPosition) -> BuildResult {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "A button has a label, an optional icon and badge, and reports clicks.",
        );
        // Reserve the showcase's place first; it is filled in once the controls below
        // it have been read.
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let label = ds.text_field(props.next(), "label", "Label", "Save");
        let badge = ds.text_field(props.next(), "badge", "Badge", "");
        let row = ds.row(props.next(), 3);
        let icon = ds.checkbox_field(row.next(), "icon", "Star icon", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);
        let padding = ds.text_field(
            props.next(),
            "padding",
            "Padding (top,right,bottom,left; try 0,2)",
            "",
        );

        // One button of each style, side by side.  Locking the click counts with
        // `refresh_lock` means that changing them asks for another build, so anything
        // built from the old counts is brought up to date.
        let mut clicks = refresh_lock(&self.clicks, site.context());
        let row = ds.row(showcase.next(), 2);
        for (i, style) in STYLES.iter().enumerate() {
            let button = ds.button(row.next(), style, style);
            // `with_value` lends the text to a closure, rather than cloning it.
            label.with_value(&mut |label| button.label().text(label));
            // A slot keeps its content until the build changes it, so an unwanted
            // badge or icon has to be blanked, not just left out ("Slots keep their
            // content").
            badge.with_value(&mut |badge| {
                if badge.is_empty() {
                    button.badge().blank();
                } else {
                    button.badge().text(badge);
                }
            });
            if icon.value() == Some(true) {
                ds.icon(button.icon(), "star");
            } else {
                button.icon().blank();
            }
            button.set_enabled(enabled.value() == Some(true));
            padding.with_value(&mut |padding| button.set_trimmed("padding", padding));
            // `is_clicked` is true in the build that follows a click: input arrives as
            // state, not as a callback.  Asking is also what tells the presenter the
            // button is live ("Asking is listening").
            if button.is_clicked() {
                clicks.as_changed()[i] += 1;
            }
        }
        let counts: Vec<String> = STYLES
            .iter()
            .zip(*clicks)
            .map(|(style, count)| format!("{style} {count}"))
            .collect();
        ds.note(showcase.next(), &format!("Clicks: {}", counts.join(", ")));
        Ok(())
    }
}
