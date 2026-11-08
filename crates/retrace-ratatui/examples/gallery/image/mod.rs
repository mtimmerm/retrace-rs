//! The `image` interface: `alt`.
//!
//! A terminal shows no images, so the only style shows the image's alternative
//! content instead.

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, Ui};

pub struct ImageDemo;

impl Demo for ImageDemo {
    fn iface(&self) -> &'static str {
        "image"
    }

    fn blurb(&self) -> &'static str {
        "An image has a source and alternative content, which is what the terminal shows."
    }

    fn build(&self, ui: &Ui, site: &dyn ChildPosition) {
        let ds = &ui.ds;
        let column = site.fragment();
        let showcase = ui.section(column.next(), "Style: alt");
        let image = ds.image(showcase.next(), "alt", Some("sunset.png"));
        image.description().text("A sunset over the sea");
        // The alternative content can be anything: here, some text art.  (Text is
        // wrapped word by word, so runs of spaces don't survive; the art avoids them.)
        let alt = image.alt().fragment();
        for line in ["\\ | /", "‾(_)‾", "~~~~~"] {
            alt.next().text(line);
        }
        ui.note(column.next(), "The source, sunset.png, is not shown.");
    }
}
