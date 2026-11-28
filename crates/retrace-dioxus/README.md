# retrace-dioxus

A [Retrace] presenter for [Dioxus] user interfaces: applications describe their UI
with Retrace build procedures, against the standard design system, and this crate
presents it with Dioxus, on any platform that Dioxus supports.

The presenter has no opinion about how elements look: it comes with layout containers,
windows, and HTML's typographic elements, and a component library, like
[`retrace-dioxus-webawesome`], registers the widgets for the rest.  With the `codegen`
feature, it also generates widgets' code from YAML mappings, which describe how an
element is rendered as HTML elements and web components.

Features:

- `desktop`: Dioxus's desktop platform, where popups open windows of their own.
- `codegen`: generating widgets from mappings.

See the [documentation](https://docs.rs/retrace-dioxus) for an overview.

This is an early release: the API will change.

## License

Licensed under either of the Apache License, Version 2.0, or the MIT license, at your
option.

[Retrace]: https://github.com/mtimmerm/retrace-rs
[Dioxus]: https://dioxuslabs.com
[`retrace-dioxus-webawesome`]: https://crates.io/crates/retrace-dioxus-webawesome
