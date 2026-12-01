//! Div and span buttons: a `<div>` and a `<span>` that report clicks like buttons, in
//! the `button` styles `div` and `span`, which have no look of their own: their class
//! gives them one.
//!
//! A div button that is a tile, with a heading and a paragraph in it, and a span button
//! that is a word in a paragraph, each counting its clicks, with their tab index and
//! whether they are enabled chosen.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use retrace_core::{
    BuildContext, BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate,
    DisplayControlExt, EncapsulatedComponent, PropValue, SelectionControlExt, SiteRef, StandardDS,
    refresh_lock,
};
use retrace_dioxus::PROP_CLASS;

use crate::design_system::{
    AppDS, BUTTON_STYLE_DIV, BUTTON_STYLE_SPAN, CONTAINER_STYLE_H4, CONTAINER_STYLE_PARA,
    DIV_BUTTON_PROP_TABINDEX, SPAN_BUTTON_PROP_TABINDEX,
};

/// The tab index choices: none, `0`, focusable, and `-1`, not.
const TAB_INDEXES: [&str; 3] = ["none", "0", "-1"];

/// The div and span button demo: a factory that puts a [`DivSpanButtonDemoInstance`] at
/// a site, which holds the click counts.
pub struct DivSpanButtonDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl DivSpanButtonDemo {
    /// A div and span button demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for DivSpanButtonDemo {
    /// Reuse the instance already at the site, keeping its state, or make a new one.
    fn at(&self, site: SiteRef) {
        site.reuse_or_set(
            |old: &DivSpanButtonDemoInstance| old.base.reset(),
            |ctx| DivSpanButtonDemoInstance::new(self.ds.clone(), ctx),
        );
    }
}

/// An instance of the div and span button demo, at its site, with the state that no
/// control holds.
#[delegate_trait(ComponentImplDelegate)]
pub struct DivSpanButtonDemoInstance {
    /// What makes the instance a node.
    base: ComponentBase,
    /// The design system, which the instance builds with.
    ds: Arc<AppDS>,
    /// How often the div button, and then the span button, were clicked.
    clicks: Mutex<[usize; 2]>,
}

impl DivSpanButtonDemoInstance {
    /// A new instance, which builds with the design system `ds`, in the build context
    /// `ctx` that it is made in.
    fn new(ds: Arc<AppDS>, ctx: &Arc<dyn BuildContext>) -> Self {
        Self {
            base: ComponentBase::new(ctx.clone()),
            ds,
            clicks: Mutex::new([0; 2]),
        }
    }
}

impl ComponentImpl for DivSpanButtonDemoInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, site: SiteRef) -> BuildResult {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A div button and a span button report clicks like a button, but have no look \
             of their own: their class gives them one, and their label slot is their \
             content, which can be anything.  Here, the div is a tile, and the span is a \
             word in a paragraph.",
        );
        let showcase = ds.section(column.next(), "The buttons");

        let props = ds.section(column.next(), "Properties");
        let tab_index = ds.choice_field(props.next(), "tabindex", "Tab index", &TAB_INDEXES, "0");
        let enabled = ds.checkbox_field(props.next(), "enabled", "Enabled", true);
        let tab_index = match tab_index.first_chosen(&TAB_INDEXES).unwrap_or("none") {
            "none" => PropValue::Null,
            index => PropValue::from(index.parse::<f64>().unwrap_or(0.0)),
        };
        let enabled = enabled.value() == Some(true);

        // Locking the click counts with `refresh_lock` means that changing them asks for
        // another build, so anything built from the old counts is brought up to date.
        let mut clicks = refresh_lock(&self.clicks, site.context());

        // A div button that is a tile: its class, in the app's stylesheet, gives it its
        // look, and its label slot holds a heading and a paragraph.
        let tile = ds.button(showcase.next(), BUTTON_STYLE_DIV, "tile");
        tile.init_str(PROP_CLASS, "box app-tile");
        tile.set_prop(DIV_BUTTON_PROP_TABINDEX, tab_index.clone());
        tile.set_enabled(enabled);
        let parts = ds.column(tile.label(), 8.0);
        ds.container(parts.next(), CONTAINER_STYLE_H4)
            .content()
            .text("A tile");
        ds.container(parts.next(), CONTAINER_STYLE_PARA)
            .content()
            .text("The whole of this box is a div button: click anywhere in it.");
        if tile.is_clicked() {
            clicks.as_changed()[0] += 1;
        }

        // A span button that is a word in a paragraph, among the paragraph's text.
        let para = ds.container(showcase.next(), CONTAINER_STYLE_PARA);
        let parts = para.content().fragment();
        parts.next().text("A span button is inline: this ");
        let word = ds.button(parts.next(), BUTTON_STYLE_SPAN, "word");
        word.init_str(PROP_CLASS, "app-word-button");
        word.set_prop(SPAN_BUTTON_PROP_TABINDEX, tab_index);
        word.set_enabled(enabled);
        word.label().text("word");
        parts.next().text(" is one.");
        if word.is_clicked() {
            clicks.as_changed()[1] += 1;
        }

        let [div, span] = *clicks;
        ds.note(showcase.next(), &format!("Clicks: div {div}, span {span}"));
        Ok(())
    }
}
