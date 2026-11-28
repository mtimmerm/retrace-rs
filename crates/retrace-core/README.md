# retrace-core

The core of [Retrace], an "out-of-order, immediate input" UI framework for Rust.

"Immediate input" means that an app doesn't write callbacks or event handlers: when it
builds a control, it asks the control for its input, like whether a button was
clicked.  "Out-of-order" means that it doesn't keep its own copies of the state that
the controls already hold: it can build a control before what depends on it, even if
that is shown first, and fill that in once it has read the control.

Retrace combines the advantages of immediate-mode and retained-mode user interfaces in
a way that works much like React, but without a virtual DOM or diffing of element
trees.  A retained tree of nodes is populated by immediate-mode-style *build
procedures*, which describe what should be at each site of the tree, top to bottom;
each site reuses the node already there when it is of the right kind, so state is kept
from one build to the next, and only what changed is presented.

This crate has:

- the tree: nodes, sites, fragments, and selections, and the components that put
  nodes in them;
- the standard design system: buttons, inputs, selection groups, containers,
  expanders, and the rest, as control interfaces that applications build with;
- the element protocol, through which the standard controls are presented by a
  *presenter*, like [`retrace-ratatui`] or [`retrace-dioxus`].

See the [documentation](https://docs.rs/retrace-core) for an overview.

This is an early release: the API will change.

## License

Licensed under either of the Apache License, Version 2.0, or the MIT license, at your
option.

[Retrace]: https://github.com/mtimmerm/retrace-rs
[`retrace-ratatui`]: https://crates.io/crates/retrace-ratatui
[`retrace-dioxus`]: https://crates.io/crates/retrace-dioxus
