# retrace-dioxus-bulma-example

A multi-platform [Retrace] app on [Dioxus], styled with [Bulma]: the starting point for a
real app, to fork.

A real, significant app has a design system with a lot of requirements, and its
component library is a part of it that it shouldn't depend on the Retrace project for:
Retrace's mission is its controller technology, not a component library that meets
every app's needs.  So rather than giving you a component library to depend on, this
crate gives you one to own.  If Dioxus is a good presentation technology for your
app, fork this crate, and make it yours.

It is put together the way a real app, which will have a real life, should be:

- **Your component library is yours.**  Its widgets are generated, by
  [`retrace-dioxus`](../retrace-dioxus)'s code generator, from mappings in this crate's
  source, `mappings`: one for each widget, describing how it renders Retrace's
  standard elements as HTML elements, with Bulma's classes.  Modify them, add to them,
  or remove the ones you don't need, to suit your app's requirements.
- **Bulma is yours too.**  Bulma's Sass sources are in the source tree, in
  `assets/bulma`, and only the parts of Bulma that the app's widgets use are bundled
  into the app.  Dioxus compiles Sass itself; its compiler is a little old, so the
  sources are patched to work with it (see [Bulma](#bulma), below).
- **It is architecturally sound.**  It has a composition root, the design system,
  which holds the app's shared state and offers the components the app is built with;
  an app component; and a configuration, with the platforms as features.  Each is in a
  place of its own, and easy to adapt to your app's needs, with no globals.

The app is a **component gallery**: Bulma's elements, components, form controls, and
layouts, mapped onto Retrace's standard elements, with a demo of each, in categories, by
the kind of element they show.  So there are a lot of mappings to start from, and an
example of using each.

```
retrace-dioxus-bulma-example/
├─ assets/
│  ├─ app.css             the app's own styles: its page's layout, and its components' classes
│  ├─ link_button.scss    the look of the link buttons, made of Bulma's variables and mixins
│  ├─ slider.scss         the look of the sliders, which Bulma has none of its own for
│  ├─ bulma/              Bulma's Sass sources
│  └─ fontawesome/        Font Awesome Free's icon font, and its stylesheets
├─ mappings/              the mappings of the design system's widgets, one per widget
├─ examples/
│  └─ generate_mapped.rs  generates the widgets' code from their mappings
├─ src/
│  ├─ main.rs             the entry point: the design system, the root renderer, and the presenter
│  ├─ app_state.rs        the app's shared state, which the design system holds
│  ├─ design_system/
│  │  ├─ mod.rs           the design system: the app's composition root, its components, and the
│  │  │                   registration of its widgets and the assets they use
│  │  ├─ components.rs    the design system's own components: layouts and controls
│  │  └─ mapped/          the widgets' code, generated from their mappings
│  ├─ app.rs              the app component: the gallery's page and navigation
│  └─ gallery/            the gallery's demos, one module for each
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

## Making it yours

Once you have forked it:

- Follow the `TODO`s in `Cargo.toml`: give the app its own name, and depend on the
  Retrace crates from crates.io, rather than from the Retrace workspace.
- Replace the gallery, `src/app.rs` and `src/gallery`, with your app's UI, and its
  state, in `src/app_state.rs`, with your app's.
- Keep the mappings you use, change them as your design system needs, and remove the
  others, with their lines in `install_asset`, so that the app bundles only the parts of
  Bulma it uses.  Map only the icons you use, in `mappings/icon.yml`.
- Give the app its own look, in `assets/app.css`: its primary color, say, or its
  page's layout.

## Widgets

The design system's elements are shown by widgets that are generated from mappings,
in `mappings`: each describes how a widget renders its elements as HTML elements,
with Bulma's classes, and which assets it uses, like the parts of Bulma.  After changing a mapping, or
adding or removing one, generate the widgets' code again:

```sh
cargo run -p retrace-dioxus-bulma-example --example generate_mapped
```

The app installs only the assets that its widgets use: Bulma's base styles and themes,
and then the assets that each widget names in its mapping's `install` list, by their
paths in the `assets` folder, like `bulma/elements/button.scss`.  An asset whose name
ends with `.js` is installed as a script (an ES module), and any other as a stylesheet.
An asset's path must be written out in the app's code, so `install_asset`, in
`src/design_system/mod.rs`, has a line for each: a widget that uses a new asset needs
a new line there.

## Bulma

`assets/bulma` has the Sass sources of Bulma 1.0.4, the `sass` directory of
[jgthms/bulma](https://github.com/jgthms/bulma/tree/main/sass) at commit
`7e6e20c230b07d75ee794ad2b7ecc84bbe4292f6`, with Bulma's license (MIT).

They are patched in three ways: twice for the Sass compiler that the Dioxus CLI uses,
[grass](https://github.com/connorskees/grass), and once for the app's theme:

- grass doesn't have the newest Sass color functions.  In `utilities/functions.scss`
  and `utilities/css-variables.scss`, each `color.channel($color, "red", $space: rgb)`
  is `color.red($color)` (and so on, for the green, blue, hue, saturation, and
  lightness channels), and the `$space: hsl` argument of `color.adjust`, which adjusts
  lightness in HSL anyway, is left out.
- grass ignores `@extend` of a placeholder selector from another module.  Each
  `@extend` of one of the placeholders in `utilities/extends.scss`, like `%control`,
  and of `%input`, from `form/shared.scss`, is an `@include` of the mixin that the
  placeholder includes, like `controls.control`, with an `@use` of the mixin's module
  where the file had none.  The rules are repeated for each selector, rather than
  shared by a list of selectors.

- Bulma defines its variables on `:root`, which assumes that the theme class is on
  `<html>`, but the app's is on the presenter's app root, `.retrace-app-root`, so
  variables that Bulma's theme blocks don't define themselves, like
  `--bulma-strong-color`, would keep their light theme values.  In
  `utilities/initial-variables.scss`, `$variables-host`, where Bulma defines them, is
  `:root, .retrace-app-root`, so that they resolve in the app's theme.

The compiled styles are Bulma's, but for rounding: the patched functions round the
RGB channels, and the dark theme's darkest "on scheme" colors are 0% light, rather
than less.

The app's primary color is Bulma's blue, which Bulma calls its "link" color, and the
app calls no color "link": the word is for links, and buttons that look like links.
`assets/app.css` gives Bulma's primary color variables the link color's values, in
both themes, so Bulma's `primary` classes are blue, and the app has no `link` color.

## Font Awesome

Bulma's icons are drawn with an icon font, and `assets/fontawesome` has Font Awesome
Free 7.3.0's, from its npm package, `@fortawesome/fontawesome-free`: its core
stylesheet, `css/fontawesome.min.css`, and each of its free families' stylesheet and
font, `solid`, `regular`, and `brands`, in `css` and `webfonts`, with its license.  The
design system installs all of them, so the icon mapping, `mappings/icon.yml`, can be
given any of Font Awesome Free's icons: it maps about a hundred, as
`retrace-dioxus-webawesome` does.

## License

The app's own code is licensed under either of the Apache License, Version 2.0, or the
MIT license, at your option.  Bulma's files are under the MIT license, in
`assets/bulma/LICENSE`.  Font Awesome Free's fonts are under the SIL OFL 1.1 license,
its stylesheets under the MIT license, and its icons under the CC BY 4.0 license, in
`assets/fontawesome/LICENSE.txt`.

[Retrace]: https://github.com/mtimmerm/retrace-rs
[Dioxus]: https://dioxuslabs.com
[Bulma]: https://bulma.io
