//! Loading feedback: `<wa-skeleton>` and `<wa-spinner>`, in the `display` styles
//! `skeleton` and `spinner`.
//!
//! A card whose content is loading, as skeletons and a spinner, until it is switched to
//! loaded.  The demo needs no state: everything it shows comes from its controls.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus::{PROP_CLASS, PROP_STYLE};
use retrace_dioxus_webawesome::{
    DISPLAY_STYLE_SKELETON, DISPLAY_STYLE_SPINNER, SKELETON_PROP_EFFECT,
};

use crate::common::GalleryDS;

const EFFECTS: [&str; 3] = ["none", "pulse", "sheen"];

pub struct FeedbackDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl FeedbackDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for FeedbackDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A skeleton is a placeholder where content will appear once it has loaded; a \
             spinner shows that something is in progress.",
        );
        let showcase = ds.section(column.next(), "Loading");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let effect = ds.choice_field(row.next(), "effect", "Skeleton effect", &EFFECTS, "sheen");
        let loaded = ds.checkbox_field(row.next(), "loaded", "Loaded", false);
        let effect = effect.first_chosen(&EFFECTS).unwrap_or("sheen");

        // What the section shows depends on whether the content has loaded, so each
        // state is in a site of its own, selected by name: switching back and forth
        // keeps both ("Hidden isn't unmounted").
        if loaded.value() == Some(true) {
            let content = ds.column(&*showcase.next().select("loaded"), 8.0);
            ds.container(content.next(), "h3")
                .content()
                .text("Ada Lovelace");
            ds.text(
                content.next(),
                "Mathematician, and the first to publish an algorithm for a computer.",
            );
        } else {
            let content = ds.row(&*showcase.next().select("loading"), 16.0);
            // A spinner and a skeleton have no size of their own: their classes give
            // them one, in `gallery.css`.
            let spinner = ds.display(content.next(), DISPLAY_STYLE_SPINNER);
            spinner.init_str(PROP_CLASS, "gallery-spinner");
            let lines = ds.container(content.next(), "div");
            lines.init_str(PROP_STYLE, "flex: 1; display: grid; gap: 0.5rem");
            let lines = lines.content().fragment();
            for class in ["gallery-line-short", "gallery-line", "gallery-line-medium"] {
                let line = ds.display(lines.next(), DISPLAY_STYLE_SKELETON);
                line.set_str(SKELETON_PROP_EFFECT, effect);
                line.init_str(PROP_CLASS, class);
            }
        }
    }
}
