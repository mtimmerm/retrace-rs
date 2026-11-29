//! Blocks and boxes: Bulma's `block`, a `<div>` that spaces itself from the next, and
//! its `box`, a padded box with a shadow, in the `block` and `box` container styles.
//!
//! Three blocks, one above the other, and a box around a heading, a paragraph, and a
//! button.  The demo needs no state: everything it shows comes from its controls.

use std::sync::Arc;

use retrace_core::{EncapsulatedComponent, SiteRef, StandardDS};

use super::text_or_blank;
use crate::design_system::{
    AppDS, BUTTON_STYLE_PRIMARY_NORMAL, CONTAINER_STYLE_BLOCK, CONTAINER_STYLE_BOX,
    CONTAINER_STYLE_H4, CONTAINER_STYLE_PARA,
};

/// The block and box demo.
pub struct BlockBoxDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl BlockBoxDemo {
    /// A block and box demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for BlockBoxDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A block spaces itself from the block after it, with Bulma's spacing, so a \
             stack of blocks needs no column with gaps of its own.  A box is a padded box \
             with a shadow, around anything.",
        );
        let blocks = ds.section(column.next(), "Blocks");
        let boxes = ds.section(column.next(), "Box");

        let props = ds.section(column.next(), "Properties");
        let text = ds.text_field(props.next(), "text", "Box text", "A box around anything.");

        // Blocks, in a plain `div`, whose own margins space them.
        let stack = ds.container(blocks.next(), "div");
        let stack = stack.content().fragment();
        for text in [
            "This is a block: it is spaced from the next one.",
            "And this is another.",
            "The last block has no space after it.",
        ] {
            ds.container(stack.next(), CONTAINER_STYLE_BLOCK)
                .content()
                .text(text);
        }

        let the_box = ds.container(boxes.next(), CONTAINER_STYLE_BOX);
        let parts = the_box.content().fragment();
        ds.container(parts.next(), CONTAINER_STYLE_H4)
            .content()
            .text("A box");
        let para = ds.container(parts.next(), CONTAINER_STYLE_PARA);
        text.with_value(&mut |text| text_or_blank(para.content(), text));
        let button = ds.button(parts.next(), BUTTON_STYLE_PRIMARY_NORMAL, "box-button");
        button.label().text("Inside the box");
        button.is_clicked();
    }
}
