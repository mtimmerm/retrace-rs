//! The typographic containers that the Dioxus presenter has of its own: HTML's elements
//! for text, as `container` styles named for them, like `h1`, `para`, and `b`, the link,
//! and the link button.  Web Awesome's native styles give them its look.
//!
//! Headings and a paragraph of mixed text, and a link button that sets the text back
//! from the application's side.  The text is the field's own state, so the demo needs
//! none.

use std::sync::Arc;

use retrace::{ChildPosition, DisplayControlExt, EncapsulatedComponent, StandardDS};
use retrace_dioxus::{BUTTON_STYLE_LINK, CONTAINER_STYLE_LINK, PROP_HREF};

use crate::common::GalleryDS;

/// The text the headings show unless something else is typed.
const DEFAULT_TEXT: &str = "The quick brown fox";

pub struct TypographyDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl TypographyDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for TypographyDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A typographic container wraps its content in one of HTML's elements for \
             text: its style is the element's name, like h1, b, or code, or para for a \
             paragraph.",
        );
        let headings = ds.section(column.next(), "Headings");
        let inline = ds.section(column.next(), "Text");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let text = ds.text_field(row.next(), "text", "Heading text", DEFAULT_TEXT);
        // A link button is an `<a>` that acts as a button: it reports clicks, and goes
        // nowhere.
        let reset = ds.button(row.next(), BUTTON_STYLE_LINK, "reset");
        reset.label().text("Set it back");
        if reset.is_clicked() {
            text.set_value(DEFAULT_TEXT.to_owned());
        }

        for style in ["h1", "h2", "h3", "h4", "h5", "h6"] {
            let heading = ds.container(headings.next(), style);
            text.with_value(&mut |text| heading.content().text(text));
        }

        // A paragraph of runs of text and inline containers, side by side in its
        // content's fragment.
        let para = ds.container(inline.next(), "para");
        let parts = para.content().fragment();
        parts.next().text("Text can be ");
        for (style, text) in [
            ("b", "bold"),
            ("i", "emphasized"),
            ("code", "code"),
            ("mark", "marked"),
            ("small", "small"),
        ] {
            ds.container(parts.next(), style).content().text(text);
            parts.next().text(", ");
        }
        parts.next().text("with a");
        ds.container(parts.next(), "sub")
            .content()
            .text("subscript");
        parts.next().text(" or a");
        ds.container(parts.next(), "sup")
            .content()
            .text("superscript");
        parts.next().text(", or a ");
        // A link goes to its `href`; in a desktop app, that would replace the app, so
        // this one goes nowhere.
        let link = ds.container(parts.next(), CONTAINER_STYLE_LINK);
        link.init_str(PROP_HREF, "#");
        link.content().text("link");
        parts.next().text(".");

        let quote = ds.container(inline.next(), "blockquote");
        let parts = quote.content().fragment();
        ds.container(parts.next(), "q")
            .content()
            .text("The Analytical Engine weaves algebraic patterns just as the Jacquard loom weaves flowers and leaves.");
        parts.next().text(" ");
        ds.container(parts.next(), "cite")
            .content()
            .text("Ada Lovelace");
    }
}
