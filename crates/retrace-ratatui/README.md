# retrace-ratatui

A [Retrace] presenter for [ratatui] terminal user interfaces: applications describe
their UI with Retrace build procedures, against the standard design system, and this
crate presents it in the terminal.  It comes with a default component library:
widgets for the standard elements (buttons, inputs, selection groups, boxes, and
more).

```rust
use std::error::Error;
use std::sync::Arc;

use retrace_core::{
    BuildContext, ElementUiHost, ErrorReporter, RetraceElementAppHandler, StandardDS,
    StandardElementDS, WindowControl,
};
use retrace_ratatui::RatatuiUiHost;
use retrace_ratatui::default_widgets::register_default_widgets;

fn main() {
    let errors: Arc<dyn ErrorReporter> =
        Arc::new(|context: &str, error: &dyn Error| eprintln!("{context}: {error}"));
    let ds = StandardElementDS::new();
    // The app's build procedure: it runs again whenever something it read changes.
    // Returning false closes the app.
    let renderer = move |_: &dyn BuildContext, root: &dyn WindowControl| {
        let column = ds.container(root.content(), "col").content().fragment();
        column.next().text("Hello, world!");
        let close = ds.button(column.next(), "primary", "close");
        close.label().text("Close");
        !close.is_clicked()
    };
    let mut host = RatatuiUiHost::new(errors.clone());
    register_default_widgets(&mut host);
    host.run(Box::new(RetraceElementAppHandler::new(Arc::new(renderer), errors)));
}
```

The `counter` and `gallery` examples show more:

```sh
cargo run -p retrace-ratatui --example gallery
```

See the [documentation](https://docs.rs/retrace-ratatui) for an overview.

This is an early release: the API will change.

## License

Licensed under either of the Apache License, Version 2.0, or the MIT license, at your
option.

[Retrace]: https://github.com/mtimmerm/retrace-rs
[ratatui]: https://ratatui.rs
