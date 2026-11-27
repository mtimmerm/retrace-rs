# Retrace

Retrace is an "immediate input" UI framework for Rust.  It combines the advantages of
immediate-mode and retained-mode user interfaces in a way that works much like React,
but without a virtual DOM or diffing of element trees: build procedures describe the
UI, top to bottom, and each site in a retained tree of nodes reuses the node already
there when it can, so state is kept where it belongs and presenters only update what
changed.

Applications are written against Retrace's standard design system, and presented by a
*presenter*, which speaks Retrace's element protocol: in a terminal with ratatui, or
with Dioxus on the desktop, the web, or anywhere else Dioxus runs.

| Crate | What it is |
|---|---|
| [`retrace-core`](crates/retrace-core) | The framework: nodes, sites, components, the standard design system, and the element protocol. |
| [`retrace-ratatui`](crates/retrace-ratatui) | A presenter for [ratatui] terminal UIs, with widgets for the standard elements. |
| [`retrace-dioxus`](crates/retrace-dioxus) | A presenter for [Dioxus] UIs, and a generator of widgets from YAML mappings. |
| [`retrace-dioxus-webawesome`](crates/retrace-dioxus-webawesome) | [Web Awesome] widgets for the Dioxus presenter. |

Each presenter crate has examples, including a gallery of its widgets:

```sh
cargo run -p retrace-ratatui --example gallery
cargo run -p retrace-dioxus-webawesome --example gallery --features desktop
```

This is an early release: the API will change.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT), at your option.  `retrace-dioxus-webawesome` also comes with
files from Web Awesome (MIT) and Font Awesome Free (CC BY 4.0), under their licenses.

Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual
licensed as above, without any additional terms or conditions.

[ratatui]: https://ratatui.rs
[Dioxus]: https://dioxuslabs.com
[Web Awesome]: https://webawesome.com
