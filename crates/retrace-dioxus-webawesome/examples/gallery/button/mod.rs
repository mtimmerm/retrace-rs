//! Buttons: a native `<button>` in Web Awesome's native style, in a style for each of
//! its variants in each of its sizes, and the presenter's link button.
//!
//! Shows a button of each variant, in the chosen size, with the same content, counts
//! their clicks, and lets the content and properties be changed.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use retrace::{
    BuildResult, ChildPosition, ComponentBase, ComponentImpl, ComponentImplDelegate,
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS, refresh_lock,
};
use retrace_dioxus::BUTTON_STYLE_LINK;
use retrace_dioxus_webawesome::{
    BUTTON_PROP_APPEARANCE, BUTTON_PROP_PILL, BUTTON_SIZES, BUTTON_STYLES, BUTTON_VARIANTS,
};

use crate::common::GalleryDS;

/// Web Awesome's appearances of a button.
const APPEARANCES: [&str; 5] = ["accent", "filled", "outlined", "filled-outlined", "plain"];

/// The button demo: a factory that puts a [`ButtonDemoInstance`] at a site.  The
/// factory is shared, so the demo's own state belongs to the instance, which lives at
/// the site.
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
                clicks: Mutex::new([0; BUTTON_VARIANTS.len() + 1]),
            },
        );
    }
}

/// An instance of the button demo, at its site: a component node, with the state that
/// no control holds.
#[delegate_trait(ComponentImplDelegate)]
pub struct ButtonDemoInstance {
    base: ComponentBase,
    ds: Arc<GalleryDS>,
    /// The demo's own state: how often each variant's button was clicked, and then the
    /// link button.  No control holds that, so the demo has to.
    clicks: Mutex<[usize; BUTTON_VARIANTS.len() + 1]>,
}

impl ComponentImpl for ButtonDemoInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    /// Build the demo into the instance's own site.
    fn build(&self, site: &dyn ChildPosition) -> BuildResult {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A button has a label, an optional icon and badge, and reports clicks.  Its \
             style is its variant and size, like brand-m.",
        );
        // Reserve the showcase's place first; it is filled in once the controls below
        // it have been read.
        let showcase = ds.section(column.next(), "Variants");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let label = ds.text_field(row.next(), "label", "Label", "Save");
        let badge = ds.text_field(row.next(), "badge", "Badge", "");
        let size = ds.choice_field(props.next(), "size", "Size", &BUTTON_SIZES, "m");
        let appearance = ds.choice_field(
            props.next(),
            "appearance",
            "Appearance",
            &APPEARANCES,
            "accent",
        );
        let row = ds.row(props.next(), 24.0);
        let icon = ds.checkbox_field(row.next(), "icon", "Star icon", false);
        let pill = ds.checkbox_field(row.next(), "pill", "Pill", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        // A choice group always has a choice, but falling back to the default costs
        // nothing.
        let size = size.first_chosen(&BUTTON_SIZES).unwrap_or("m");
        let size = BUTTON_SIZES.iter().position(|s| *s == size).unwrap_or(2);
        let appearance = appearance.first_chosen(&APPEARANCES).unwrap_or("accent");

        // One button of each variant, side by side, then the link button.  Locking the
        // click counts with `refresh_lock` means that changing them asks for another
        // build, so anything built from the old counts is brought up to date.
        let mut clicks = refresh_lock(&self.clicks, site.context());
        let row = ds.row(showcase.next(), 8.0);
        for i in 0..=BUTTON_VARIANTS.len() {
            // The style of each variant in the chosen size: styles are `&'static str`,
            // so they come from the widget's list of them.  Choosing another size
            // replaces the buttons, since a standard control is only reused at its site
            // if its style is the same ("Identity is the site").
            let style = match BUTTON_VARIANTS.get(i) {
                Some(_) => BUTTON_STYLES[i * BUTTON_SIZES.len() + size],
                None => BUTTON_STYLE_LINK,
            };
            let button = ds.button(row.next(), style, &format!("button{i}"));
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
            button.set_str(BUTTON_PROP_APPEARANCE, appearance);
            button.set_bool(BUTTON_PROP_PILL, pill.value() == Some(true));
            button.set_enabled(enabled.value() == Some(true));
            // `is_clicked` is true in the build that follows a click: input arrives as
            // state, not as a callback.  Asking is also what tells the presenter the
            // button is live ("Asking is listening").
            if button.is_clicked() {
                clicks.as_changed()[i] += 1;
            }
        }
        let counts: Vec<String> = BUTTON_VARIANTS
            .iter()
            .chain(["link"].iter())
            .zip(*clicks)
            .map(|(variant, count)| format!("{variant} {count}"))
            .collect();
        ds.note(showcase.next(), &format!("Clicks: {}", counts.join(", ")));
        Ok(())
    }
}
