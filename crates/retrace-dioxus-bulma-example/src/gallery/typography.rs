//! Typography: HTML's elements for text, as `container` styles named for them, like
//! `h1`, `para`, `b`, and `link`, and Bulma's `label`, which labels form controls.
//!
//! Headings and a paragraph of mixed text, a quotation, labels in each of their sizes,
//! and a link button that sets the heading text back from the application's side.  The
//! text is the field's own state, so the demo needs none.

use std::sync::Arc;

use retrace_core::{DisplayControlExt, EncapsulatedComponent, SiteRef, StandardDS};

use crate::design_system::{
    AppDS, BUTTON_STYLE_LINK_NORMAL, CONTAINER_STYLE_B, CONTAINER_STYLE_BLOCKQUOTE,
    CONTAINER_STYLE_CITE, CONTAINER_STYLE_CODE, CONTAINER_STYLE_I, CONTAINER_STYLE_LABEL,
    CONTAINER_STYLE_LINK, CONTAINER_STYLE_MARK, CONTAINER_STYLE_PARA, CONTAINER_STYLE_Q,
    CONTAINER_STYLE_SMALL, CONTAINER_STYLE_SUB, CONTAINER_STYLE_SUP, LABEL_PROP_SIZE,
    LINK_PROP_HREF, TITLE_STYLES,
};

/// The text the headings show unless something else is typed.
const DEFAULT_TEXT: &str = "The quick brown fox";

/// Bulma's sizes of a label.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The typography demo.
pub struct TypographyDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl TypographyDemo {
    /// A typography demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for TypographyDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A typographic container wraps its content in one of HTML's elements for \
             text: its style is the element's name, like h1, b, or code, or para for a \
             paragraph.  A label labels a form control, as Bulma's do.",
        );
        // Reserve the sections' places first; the headings are filled in once the text
        // field below them has been read.
        let headings = ds.section(column.next(), "Headings");
        let text = ds.section(column.next(), "Text");
        let labels = ds.section(column.next(), "Labels");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let heading_text = ds.text_field(row.next(), "text", "Heading text", DEFAULT_TEXT);
        // A link button is an `<a>` that acts as a button: it reports clicks, and goes
        // nowhere.
        let reset = ds.button(row.next(), BUTTON_STYLE_LINK_NORMAL, "reset");
        reset.label().text("Set it back");
        if reset.is_clicked() {
            heading_text.set_value(DEFAULT_TEXT.to_owned());
        }

        // A heading of each level: the styles `h1` to `h6`, in order.
        for style in TITLE_STYLES {
            let heading = ds.container(headings.next(), style);
            heading_text.with_value(&mut |text| {
                heading
                    .content()
                    .text(format!("{}: {}", style, text).as_str())
            });
        }

        self.text(text.next());

        // A quotation, set apart, with its source.
        let quote = ds.container(text.next(), CONTAINER_STYLE_BLOCKQUOTE);
        let parts = quote.content().fragment();
        ds.container(parts.next(), CONTAINER_STYLE_Q)
            .content()
            .text(
                "The Analytical Engine weaves algebraic patterns just as the Jacquard loom \
             weaves flowers and leaves.",
            );
        parts.next().text(" ");
        ds.container(parts.next(), CONTAINER_STYLE_CITE)
            .content()
            .text("Ada Lovelace");

        // A label in each size, above the text it labels.
        for size in SIZES {
            let column = ds.column(labels.next(), 0.0);
            let label = ds.container(column.next(), CONTAINER_STYLE_LABEL);
            label.init_str(LABEL_PROP_SIZE, size);
            label.content().text(&format!("A {size} label"));
            ds.note(column.next(), "What it labels");
        }
    }
}

impl TypographyDemo {
    /// A paragraph of runs of text and inline containers, side by side in its content's
    /// fragment, at `site`.
    fn text(&self, site: SiteRef) {
        let ds = &*self.ds;
        let para = ds.container(site, CONTAINER_STYLE_PARA);
        let parts = para.content().fragment();
        parts.next().text("Text can be ");
        for (style, text) in [
            (CONTAINER_STYLE_B, "bold"),
            (CONTAINER_STYLE_I, "emphasized"),
            (CONTAINER_STYLE_CODE, "code"),
            (CONTAINER_STYLE_MARK, "marked"),
            (CONTAINER_STYLE_SMALL, "small"),
        ] {
            ds.container(parts.next(), style).content().text(text);
            parts.next().text(", ");
        }
        parts.next().text("with a");
        ds.container(parts.next(), CONTAINER_STYLE_SUB)
            .content()
            .text("subscript");
        parts.next().text(" or a");
        ds.container(parts.next(), CONTAINER_STYLE_SUP)
            .content()
            .text("superscript");
        parts.next().text(", or a ");
        // A link goes to its `href`; in a desktop app, that would replace the app, so
        // this one goes nowhere.
        let link = ds.container(parts.next(), CONTAINER_STYLE_LINK);
        link.init_str(LINK_PROP_HREF, "#");
        link.content().text("link");
        parts.next().text(".");
    }
}
