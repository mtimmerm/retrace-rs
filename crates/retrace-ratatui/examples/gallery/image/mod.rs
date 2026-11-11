//! The `image` interface: `alt`.
//!
//! A terminal shows no images, so the only style shows the image's alternative
//! content instead.

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::GalleryDS;

pub struct ImageDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl ImageDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ImageDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "An image has a source and alternative content, which is what the terminal shows.",
        );
        let showcase = ds.section(column.next(), "Style: alt");
        let image = ds.image(showcase.next(), "alt", Some("sunset.png"));
        image.description().text("A sunset over the sea");
        // The alternative content can be anything: here, some text art.  (Text is
        // wrapped word by word, so runs of spaces don't survive; the art avoids them.)
        let alt = image.alt().fragment();
        for line in ["\\ | /", "‾(_)‾", "~~~~~"] {
            alt.next().text(line);
        }
        ds.note(column.next(), "The source, sunset.png, is not shown.");
    }
}
