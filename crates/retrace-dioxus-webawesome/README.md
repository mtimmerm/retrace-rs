# retrace-dioxus-webawesome

A component library of [Web Awesome] widgets for [`retrace-dioxus`], the [Retrace]
presenter for Dioxus: the standard Retrace elements, presented with Web Awesome's
components, and with native form controls in Web Awesome's style.  The widgets are
generated from mappings, which describe how the elements are rendered as HTML elements
and web components.

```rust,ignore
let mut host = DioxusAppUiHost::new(errors);
retrace_dioxus_webawesome::register_widgets(&mut host);
```

Web Awesome's files, and about a hundred of Font Awesome Free's icons, come with the
crate, so apps work offline.  The examples run on the desktop:

```sh
cargo run -p retrace-dioxus-webawesome --example hello_world --features desktop
cargo run -p retrace-dioxus-webawesome --example gallery --features desktop
```

See the [documentation](https://docs.rs/retrace-dioxus-webawesome) for an overview.

This is an early release: the API will change.

## License

The crate's own code is licensed under either of the Apache License, Version 2.0, or
the MIT license, at your option.  It comes with files from Web Awesome, under the MIT
license, and icons from Font Awesome Free, under the CC BY 4.0 license, in its `vendor`
folder, with their licenses.

[Web Awesome]: https://webawesome.com
[`retrace-dioxus`]: https://crates.io/crates/retrace-dioxus
[Retrace]: https://github.com/mtimmerm/retrace-rs
