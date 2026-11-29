//! Buttons: a native `<button>` with Bulma's `button` class, in a style for each of its
//! colors in each of its sizes, and the link button, an `<a>` that looks like a link, in
//! the same sizes.
//!
//! Shows a button of each color, and then a link button, in the chosen size, with the
//! same label, counts their clicks, and lets the label and properties be changed.  The
//! link button is only outlined, inverted, and rounded as links are: not at all.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use retrace_core::{
    BuildContext, BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate,
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
    refresh_lock,
};

use crate::design_system::{
    AppDS, BUTTON_COLORS, BUTTON_PROP_INVERTED, BUTTON_PROP_LOADING, BUTTON_PROP_OUTLINED,
    BUTTON_PROP_ROUNDED, BUTTON_SIZES, BUTTON_STYLES, LINK_BUTTON_PROP_LOADING, LINK_BUTTON_STYLES,
};

/// The number of buttons the demo counts the clicks of: one of each color, and the
/// link button.
const BUTTONS: usize = BUTTON_COLORS.len() + 1;

/// The button demo: a factory that puts a [`ButtonDemoInstance`] at a site.  The
/// factory is shared, so the demo's own state belongs to the instance, which lives at
/// the site.
pub struct ButtonDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl ButtonDemo {
    /// A button demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ButtonDemo {
    /// Reuse the instance already at the site, keeping its state, or make a new one.
    fn at(&self, site: SiteRef) {
        site.reuse_or_set(
            |old: &ButtonDemoInstance| old.base.reset(),
            |ctx| ButtonDemoInstance::new(self.ds.clone(), ctx),
        );
    }
}

/// An instance of the button demo, at its site: a component node, with the state that
/// no control holds.
#[delegate_trait(ComponentImplDelegate)]
pub struct ButtonDemoInstance {
    /// What makes the instance a node.
    base: ComponentBase,
    /// The design system, which the instance builds with.
    ds: Arc<AppDS>,
    /// The demo's own state: how often each color's button was clicked, and then the
    /// link button.  No control holds that, so the demo has to.
    clicks: Mutex<[usize; BUTTONS]>,
}

impl ButtonDemoInstance {
    /// A new instance, which builds with the design system `ds`, in the build context
    /// `ctx` that it is made in.
    fn new(ds: Arc<AppDS>, ctx: &Arc<dyn BuildContext>) -> Self {
        Self {
            base: ComponentBase::new(ctx.clone()),
            ds,
            clicks: Mutex::new([0; BUTTONS]),
        }
    }
}

impl ComponentImpl for ButtonDemoInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    /// Build the demo into the instance's own site.
    fn build(&self, site: SiteRef) -> BuildResult {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A button has a label, and an optional icon, and reports clicks.  Its style \
             is its color and size, like primary-normal.",
        );
        // Reserve the showcase's place first; it is filled in once the controls below
        // it have been read.
        let showcase = ds.section(column.next(), "Colors");

        let props = ds.section(column.next(), "Properties");
        let label = ds.text_field(props.next(), "label", "Label", "Save");
        let size = ds.choice_field(props.next(), "size", "Size", &BUTTON_SIZES, "normal");
        let row = ds.row(props.next(), 24.0);
        let outlined = ds.checkbox_field(row.next(), "outlined", "Outlined", false);
        let inverted = ds.checkbox_field(row.next(), "inverted", "Inverted", false);
        let rounded = ds.checkbox_field(row.next(), "rounded", "Rounded", false);
        let loading = ds.checkbox_field(row.next(), "loading", "Loading", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        // A choice group always has a choice, but falling back to the default costs
        // nothing.
        let size = size.first_chosen(&BUTTON_SIZES).unwrap_or("normal");
        let size = BUTTON_SIZES.iter().position(|s| *s == size).unwrap_or(1);

        // One button of each color, side by side, then the link button.  Locking the
        // click counts with `refresh_lock` means that changing them asks for another
        // build, so anything built from the old counts is brought up to date.
        let mut clicks = refresh_lock(&self.clicks, site.context());
        let row = ds.row(showcase.next(), 8.0);
        for i in 0..BUTTONS {
            // The style of each color in the chosen size: styles are `&'static str`, so
            // they come from the widget's list of them.  Choosing another size replaces
            // the buttons, since a standard control is only reused at its site if its
            // style is the same.  The link button's sizes are the buttons', in the same
            // order.
            let color = BUTTON_COLORS.get(i);
            let (style, id) = match color {
                Some(color) => (
                    BUTTON_STYLES[i * BUTTON_SIZES.len() + size],
                    format!("button-{color}"),
                ),
                None => (LINK_BUTTON_STYLES[size], "button-link".to_owned()),
            };
            let button = ds.button(row.next(), style, &id);
            // `with_value` lends the text to a closure, rather than cloning it.
            label.with_value(&mut |label| button.label().text(label));
            if color.is_some() {
                button.set_bool(BUTTON_PROP_OUTLINED, outlined.value() == Some(true));
                button.set_bool(BUTTON_PROP_INVERTED, inverted.value() == Some(true));
                button.set_bool(BUTTON_PROP_ROUNDED, rounded.value() == Some(true));
                button.set_bool(BUTTON_PROP_LOADING, loading.value() == Some(true));
            } else {
                button.set_bool(LINK_BUTTON_PROP_LOADING, loading.value() == Some(true));
            }
            button.set_enabled(enabled.value() == Some(true));
            // `is_clicked` is true in the build that follows a click: input arrives as
            // state, not as a callback.  Asking is also what makes the button live.
            if button.is_clicked() {
                clicks.as_changed()[i] += 1;
            }
        }
        let counts: Vec<String> = BUTTON_COLORS
            .iter()
            .chain(["link button"].iter())
            .zip(*clicks)
            .map(|(name, count)| format!("{name} {count}"))
            .collect();
        ds.note(showcase.next(), &format!("Clicks: {}", counts.join(", ")));
        Ok(())
    }
}
