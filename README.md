# Retrace

This repository provides the **Rust** version of **Retrace UI**, a hopefully
revolutionary new way to define user interfaces.  TypeScript and Python versions are coming soon.

Several crates are provided here.

| Crate | What it is |
|---|---|
| [`retrace-core`](crates/retrace-core) | The framework: nodes, sites, components, the standard design system, and the element protocol. |
| [`retrace-ratatui`](crates/retrace-ratatui) | A presenter for [ratatui] terminal UIs, with widgets for the standard elements. |
| [`retrace-dioxus`](crates/retrace-dioxus) | A presenter for [Dioxus] UIs, and a generator of widgets from YAML mappings. |
| [`retrace-dioxus-webawesome`](crates/retrace-dioxus-webawesome) | [Web Awesome] widgets for the Dioxus presenter. |
| [`retrace-dioxus-bulma-example`](crates/retrace-dioxus-bulma-example) | A multi-platform Dioxus app styled with [Bulma], to fork as a starting point for new apps. |

The remainder of this document will make sense of those descriptions.



## Retrace is...

### an **OUT-OF-ORDER, IMMEDIATE INPUT** UI system;

**"Immediate input"** means that you won't be writing any kind of "callback" or "event handler".  **"Out-of-order"**
means that you won't be managing redundant copies of state that is already in the controls.

<details>
<summary>more...</summary>

In Retrace, when you define a control, you can get its input:
```rust
// Make a button in the next position in the main column
if ds.simple_button(main_col.next(), "Click me!").is_clicked() {
  perform_the_button_click_action();
}
```

This works by combining the principles of immediate-mode UIs with React-style rerendering.  When things change
that are relevant to your UI, the UI is rebuilt.  When you put a button in the same place
that it was before, Retrace considers it to be a new version of the same button, and provides
you with any input that was sent to the button since the last rebuild.

Retrace also notices that you're checking to see if the button was clicked, and this *enables* the button.
By default, buttons that you're not even checking are automatically disabled.

You may be noticing a possible annoyance with this technique:  It's pretty common for controls
to come *after* the things they control in the UI.  This is where retained mode and out-of-order construction
help:

```rust
// The text goes in the next position in the main column
let result_site = main_col.next();

// The checkbox comes AFTER the text
let is_checked = ds.simple_checkbox(main_col.next(), "Check me!").value();

// But we don't have to define the text until we know its value
match is_checked {
  Some(true) => result_site.text("It's checked"),
  _ => result_site.text("It's not checked")
}
```

Since you can specify the components of your UI in *causal order*, regardless of what the display
order or tab order is, you don't need a state variable of your own to track the checkbox.

It's usually best to define your UI in *passes*.  First define everything fixed in tab order,
remembering the sites for everything that depends on input.  Then fill the placeholders
using the values of the controls in the first pass.  If there are still placeholders, do
another pass.  If this gets complicated, break your UI into *components*.
</details>

### a **CONTROLLER TECHNOLOGY**;

UI frameworks today are typically *view* technologies.  They're focused on optimizing the way
you determine what your UI looks like.  Retrace expects your app to have a **design system**
that defines the general look and feel of the app, encapsulating these view-type decisions.  The
*rest* of your code is mostly concerned with *how your app works*, and Retrace tries to make
that part easy.

### **RETARGETABLE**;

Retrace is designed to work across languages, with various view technologies, and various
component libraries.  It's even reasonably easy to bring your own.

<details>
<summary>more...</summary>

- The Retrace core provides the tools you use for building UIs.  It's completely
  unconcerned with the capabilities of your targeted UI framework; but
- Retrace core does define the *element protocol* to support UIs that are generally
  composed of things called "elements" with "properties" and "slots" for children,
  that report inputs.
- As an app developer, you will typically use the element protocol, and you will
  choose a *presenter* that determines how the elements are actually implemented.
  We provide presenters for [Ratatui](https://ratatui.rs/), an immediate-mode terminal
  UI framework, and [Dioxus](https://dioxuslabs.com/), a robust multi-platform UI
  framework based on natively-provided web views.  We chose to support Dioxus,
  because it has a good build system and it doesn't bundle its own web browser.
- You will typically need a comprehensive *component library*.  Our Ratatui presenter
  comes with a default component library, because it's lightweight, but our Dioxus
  presenter does not.  It does provide a **code generator** that will produce component
  implementations for the Dioxus presenter from YAML files that define how the features
  of the element protocol are mapped onto HTML elements.  The same mapping files can
  be used to implement a single component library for many HTML-based presenters in
  many languages.
- We provide a mapped [component library](crates/retrace-dioxus-webawesome) that wraps the
  [Web Awesome](https://webawesome.com/)
  library. We solve all the problems involved with using Web Awesome in Dioxus, so
  you can just write an app without external dependencies on CDNs or anything like that.

If you're writing an app with `retrace-dioxus-webawesome`, for example, then all of
the capabilities of the component library are provided through the element protocol --
you can create elements, set properties, get input, etc. -- but this is pretty verbose,
and because the code in the core and the Dioxus presenter has nothing to do with Web
Awesome, this interface isn't as strongly typed as you would probably like.  As mentioned
above, however, Retrace expects your app to have a **design system** that closes the
circle.

The design system that you write implements the common look and feel of your app.  You
know that you're using Web Awesome, so you can write Web-Awesome specific code that
provides strongly-typed interfaces to the rest of your app, calling the generic element
protocol underneath.
</details>

### **REMOTABLE**;

(support coming soon)

<details>
<summary>more...</summary>

The element protocol that Retrace core defines is suitable for transmission: in-process,
inter-process, or over a network.  In the future, we will provide for apps that run remotely
over `ssh` and display on a local presenter.  When the TypeScript version ships, we'll
provide for Rust/WASM apps that display on JavaScript presenters in the host browser.
</details>

### **EXPLICIT**, and **ARCHITECTURALLY SOUND**.

In Retrace, a thing happens when a function is called to do that thing.  There is no
hidden global state tying things together.  There are no magic macros (except for [delegate-trait](https://crates.io/crates/delegate-trait), which is a little magic).  Outside of single-threaded presenters,
there are no special threads.

Your apps will also not need any global state.  Retrace apps should have a *composition root*
that constructs their state root and their design system.  The design system provides
access to the state root via constructor dependency injection.  Custom components are
provided with access to the design system through constructor dependency injection.  You
can make everything in your app unit-testable without any crazy mocks.



## How To...

### Start

The first thing to do if you want to start writing a Retrace app, or want to start
experimenting, is to replicate the [counter example](https://github.com/mtimmerm/retrace-rs/blob/main/crates/retrace-ratatui/examples/counter.rs) in `retrace-ratatui`.  This clearly shows the basic steps for composing a
Retrace app.  If you're targeting Dioxus, then you can start with the [hello world example](https://github.com/mtimmerm/retrace-rs/blob/main/crates/retrace-dioxus-webawesome/examples/hello_world.rs) from `retrace-dioxus-webawesome`.  This
app is as small as possible, though, so at least read the ratatui counter example so you know how an app
should be built.  You should also be somewhat familiar with Dioxus before you start layering
Retrace on top of it.

### Start Something Big or Real

If you're making a real, significant app, then your design system is going to have a lot of requirements. It's
honestly not a good idea for you to depend on the Retrace project for your component library in the long term.
This project is all about the retrace controller technology, and its mission isn't really to provide a component
library that meets your needs.

That's why we provide [retrace-dioxus-bulma-example](crates/retrace-dioxus-bulma-example/README.md).  This
is an example app that is put together in a way
appropriate for a *real* app that's going to have a real life.  If you want to make a real app with
retrace, and [Dioxus](https://dioxuslabs.com/) is a good presentation technology for you, then you should
probably start by *forking* this example app.

<details>
<summary>why...</summary>

The bulma example uses the [Bulma CSS framework](https://bulma.io/) in an extensive way:
- Bulma Sass files are copied into the source tree. Only components you use need to be bundled into
  the app.  Dioxus supports [Sass](https://sass-lang.com/guide/) directly, but its compiler is a little old,
  so we (Claude, actually) patched them to work in dioxus.
- Code generation from [`retrace-dioxus`](crates/retrace-dioxus) is used to generate retrace elements
  for many Bulma constructs.  The example app is a **component gallery**, so there are lots.  The mappings
  are in the source, so you can modify, add, or remove them to suit your app's requirements.  This makes
  your component library *yours*, which is much better than having it be *ours*.
- The example app has a composition root, shared app state, a design system, and a configuration, all put
  together in an exemplary, architecturally sound way that will be easy to adapt to your own needs.  It's
  a good template for a real app. 
</details>

<details>
<summary>other how-tos...</summary>

### Create Components

A component in Retrace is a factory object.  Components are expected to be stateless and typically shared
in an `Arc` so they can be used by many consumers many times.  They are objects so that you can inject dependencies
via their constructors when you create them.  Components that are specific to your app should typically
store a `Weak` pointer to your design system so they can use your design system components and your app state.

Your components are dependencies of the things that use them: your design system or other components, and
should typically be constructor-injected into those dependents.

Retrace defines the [`EncapsulatedComponent`](crates/retrace-core/src/components.rs)
trait for components that require no parameters when inserted into a UI.   It has an `at` method that places an
instance of the component at a particular position in the UI.  The position is passed as a
[`SiteRef`](crates/retrace-core/src/core.rs), and you use its `reuse_or_set` or `check` method to decide
whether to reuse the existing component instance at that position or create a new one.

There is no standard trait for components that do require parameters, but the method that places them into
a UI is expected to be called `at`, and should take a `SiteRef` as its first parameter.

Components are stateless factories, but they create component instances that implement the
[`Node`](crates/retrace-core/src/core.rs) trait, and those instances can have state.  Implement the
[`ComponentImpl`](crates/retrace-core/src/components.rs) trait, with a `ComponentBase` that does all
the hard work for you.

### Manage State

State in a component instance should usually be wrapped in a `parking_lot::Mutex`, and then locked
with the [`refresh_lock`](crates/retrace-core/src/mutex_refresh.rs) function.  Its `as_changed()`
method will get you a mutable reference and trigger a component refresh when the lock is released.

Shared state should be accessed via an [`Observable`](crates/retrace-core/src/observables.rs) in an `Arc`
that components can get from your design system object.  `RwObservable` is the usual implementation of
this trait.
</details>



## Component Galleries

If you pull this repository, you can run the Ratatui and Web Awesome component gallery examples.

```sh
cargo run -p retrace-ratatui --example gallery
cargo run -p retrace-dioxus-webawesome --example gallery --features desktop
```
![galleries](docs_assets/galleries.png)

## Contributing

- I am happy to get issues against any packages in any Retrace projects.

- I would be very happy to link out to your new presenter or Retrace-related project.

- I do not intend to ever accept any PRs against `retrace-core`.

- I will consider PRs against `retrace-dioxus` from Dioxus contributors.

- I will consider PRs against `retrace-dioxus-webawesome` from Web Awesome or Dioxus
  contributors.

If this means that nobody ever sends me a PR, then I'm happy with that.  You can always fork
in whole or in part as long as you comply with the rather liberal license terms.  I won't resent you.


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
[Bulma]: https://bulma.io
