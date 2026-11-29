# retrace-dioxus-bulma-example

A multi-platform [Retrace] app on [Dioxus], styled with [Bulma]: a starting point for
new apps, to fork.

For now, it is the smallest Retrace app on Dioxus, put together the way a Retrace app
should be.  It shows "Lorem Ipsum".

```
retrace-dioxus-bulma-example/
├─ assets/
│  └─ bulma/              Bulma's Sass sources
├─ mappings/              the mappings of the design system's widgets, one per widget
├─ examples/
│  └─ generate_mapped.rs  generates the widgets' code from their mappings
├─ src/
│  ├─ main.rs             the entry point: the design system, the root renderer, and the presenter
│  ├─ app_state.rs        the app's shared state, which the design system holds
│  ├─ design_system/
│  │  ├─ mod.rs           the design system: the app's composition root, its components, and the
│  │  │                   registration of its widgets and the parts of Bulma they use
│  │  └─ mapped/          the widgets' code, generated from their mappings
│  └─ app.rs              the app component, which builds the app's UI
├─ Cargo.toml             the platforms are features: desktop (the default), web, and mobile
└─ Dioxus.toml            the Dioxus CLI's configuration
```

## Running it

With the [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started/), in this
directory:

```sh
dx serve                   # on the desktop
dx serve --platform web    # in the browser
```

The Dioxus CLI compiles Bulma's Sass into the app's stylesheets.  The app also runs
on the desktop with `cargo run -p retrace-dioxus-bulma-example`, but without the CLI,
its Sass isn't compiled, so it isn't styled.

## Widgets

The design system's elements are shown by widgets that are generated from mappings,
in `mappings`: each describes how a widget renders its elements as HTML elements,
with Bulma's classes, and which parts of Bulma it uses.  After changing a mapping, or
adding or removing one, generate the widgets' code again:

```sh
cargo run -p retrace-dioxus-bulma-example --example generate_mapped
```

The app installs only the parts of Bulma that its widgets use: its base styles and
themes, and then the parts that each widget names in its mapping's `install` list.
Each part is an asset of the app, so `install_bulma`, in `src/design_system/mod.rs`,
has a line for each: a widget that uses a new part needs a new line there.

## Bulma

`assets/bulma` has the Sass sources of Bulma 1.0.4, the `sass` directory of
[jgthms/bulma](https://github.com/jgthms/bulma/tree/main/sass) at commit
`7e6e20c230b07d75ee794ad2b7ecc84bbe4292f6`, with Bulma's license (MIT).

They are patched for the Sass compiler that the Dioxus CLI uses,
[grass](https://github.com/connorskees/grass), which doesn't have the newest Sass
color functions: in `utilities/functions.scss` and `utilities/css-variables.scss`,
each `color.channel($color, "red", $space: rgb)` is `color.red($color)` (and so on,
for the green, blue, hue, saturation, and lightness channels), and the `$space: hsl`
argument of `color.adjust`, which adjusts lightness in HSL anyway, is left out.  The
compiled styles are Bulma's, but for rounding: the patched functions round the RGB
channels, and the dark theme's darkest "on scheme" colors are 0% light, rather than
less.

## License

The app's own code is licensed under either of the Apache License, Version 2.0, or the
MIT license, at your option.  Bulma's files are under the MIT license, in
`assets/bulma/LICENSE`.

[Retrace]: https://github.com/mtimmerm/retrace-rs
[Dioxus]: https://dioxuslabs.com
[Bulma]: https://bulma.io
