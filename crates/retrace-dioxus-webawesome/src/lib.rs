//! # Web Awesome widgets for Retrace on Dioxus
//!
//! This crate presents the standard Retrace elements with [Web Awesome]'s web
//! components, for the Dioxus presenter, [`retrace_dioxus`].  The presenter itself has
//! no opinion about how elements look: an app chooses a component library, like this one,
//! and registers its widgets with its host.
//!
//! ```no_run
//! # use std::sync::Arc;
//! # use retrace_core::ErrorReporter;
//! # use retrace_dioxus::DioxusAppUiHost;
//! # fn host(errors: Arc<dyn ErrorReporter>) {
//! let mut host = DioxusAppUiHost::new(errors);
//! retrace_dioxus_webawesome::register_widgets(&mut host);
//! # }
//! ```
//!
//! The `hello_world` example is a complete app; run it on the desktop with
//! `cargo run -p retrace-dioxus-webawesome --example hello_world --features desktop`.
//! The `gallery` example shows every widget, with controls for its properties, and is
//! put together the way a bigger app is: run it with
//! `cargo run -p retrace-dioxus-webawesome --example gallery --features desktop`.
//! The crate's `desktop` feature turns on Dioxus's desktop platform, which the examples
//! need; an app enables its own platform instead.
//!
//! [`register_widgets`] also installs the parts of Web Awesome that the widgets use in
//! the host, which puts them in every app the host presents: its native styles, which
//! style HTML's own elements, like the
//! [typographic containers](retrace_dioxus#the-typographic-containers)', its default
//! theme, and the module of each Web Awesome component that a widget is made of.  With them, it
//! installs a stylesheet of the crate's own, which gives the app's root element (and
//! desktop popups' windows) the theme's surface, text color, and font, and gives layers
//! the same surface, to hide what's behind them, so the whole app has Web Awesome's
//! look.  Web Awesome's classes for the whole page, like `wa-dark` for
//! its dark mode, go in the root's [`class`](retrace_dioxus::PROP_CLASS) property.  It
//! also installs a script of the crate's own, which reports the events of Web Awesome's
//! that widgets report, but that Dioxus can't read, through the presenter's
//! [DOM event channel](retrace_dioxus::dom_events).
//!
//! Those files come with
//! the crate (Web Awesome version [`WEBAWESOME_VERSION`], under its MIT license), as a
//! Dioxus asset, so apps don't load anything from the web.  An app built with the
//! Dioxus CLI bundles them, on any platform; one run with `cargo run`, on the desktop,
//! loads them from the crate's directory.
//!
//! The `update_webawesome` example vendors them: it collects what [`register_widgets`]
//! installs, and copies those files, and every file they import, from Web Awesome's
//! package.  A widget that needs another component installs it as it registers, and
//! running the example again vendors it.
//!
//! # The widgets
//!
//! Each widget is a [renderer](retrace_dioxus::DioxusRetraceRenderer) of one element
//! interface, registered for each of the styles it supports.  The styles are named for
//! Web Awesome's own options, so that an app chooses them directly, and each has a
//! constant.
//!
//! A widget reflects its component's configuration attributes as properties of its
//! element, named in camel case, each with a constant: the page layout's
//! [`PAGE_PROP_MOBILE_BREAKPOINT`] (`mobileBreakpoint`) is `<wa-page>`'s
//! `mobile-breakpoint`, for example.  A property that isn't set leaves the component's
//! default.  Slots are named for the component's slots in the same way.
//!
//! The input widgets show their elements' values, and report the user's changes.  A Web
//! Awesome form control doesn't report its value in a way that Dioxus can read, so the
//! crate's script reports it through the presenter's
//! [DOM event channel](retrace_dioxus::dom_events), and its widget handles it.  So
//! wherever there is a native equivalent, the input widgets are native form controls,
//! which Dioxus reads directly, and which Web Awesome's native styles give the look of
//! its components: the text input and area, the number input and slider, the check box,
//! and the radio buttons.  The button is a native `<button>` too.
//!
//! | Interface | Styles | Renderer |
//! |---|---|---|
//! | `booleanInput` | `checkbox` ([`BOOLEAN_INPUT_STYLE_CHECKBOX`]): a native check box | [`render_checkbox`] |
//! | `booleanInput` | `switch` ([`BOOLEAN_INPUT_STYLE_SWITCH`]): a switch | [`render_switch`] |
//! | `button` | [`BUTTON_STYLES`]: each of the [`BUTTON_VARIANTS`] in each of the [`BUTTON_SIZES`], as in `neutral-xs` ([`BUTTON_STYLE_NEUTRAL_XS`]), as a native button | [`render_button`] |
//! | `button+` | `breadcrumb` ([`BUTTON_GROUP_STYLE_BREADCRUMB`]): a trail of the levels down to where the user is | [`render_breadcrumb`] |
//! | `button` | `breadcrumb` ([`BUTTON_STYLE_BREADCRUMB`]): a level of a breadcrumb's trail | [`render_breadcrumb_item`] |
//! | `display` | `divider-h` and `divider-v` ([`DISPLAY_STYLE_DIVIDER_H`], [`DISPLAY_STYLE_DIVIDER_V`]): a horizontal or vertical line, with a [`DIVIDER_PROP_TEXT`] label | [`render_divider`] |
//! | `display` | `qr-code` ([`DISPLAY_STYLE_QR_CODE`]): its [`QR_CODE_PROP_VALUE`] as a QR code | [`render_qr_code`] |
//! | `display` | `skeleton` ([`DISPLAY_STYLE_SKELETON`]): a placeholder for content that is loading | [`render_skeleton`] |
//! | `display` | `spinner` ([`DISPLAY_STYLE_SPINNER`]): an operation in progress | [`render_spinner`] |
//! | `icon` | the icon's name: the [`VENDORED_ICONS`], as in `house` ([`ICON_HOUSE`]), and those the app [registers](register_icon) | [`render_icon`] |
//! | `container` | `animation` ([`CONTAINER_STYLE_ANIMATION`]): content animated with one of Web Awesome's animations | [`render_animation`] |
//! | `container` | [`BADGE_STYLES`]: `badge`, and each of the [`BADGE_VARIANTS`] in each of the [`BADGE_SIZES`], as in `badge-brand-m` ([`CONTAINER_STYLE_BADGE_BRAND_M`]) | [`render_badge`] |
//! | `container` | [`CALLOUT_STYLES`]: `callout`, then each of the [`CALLOUT_VARIANTS`] in each of the [`CALLOUT_SIZES`], as in `callout-warning-m` ([`CONTAINER_STYLE_CALLOUT_WARNING_M`]): an important message, with an icon in its [`CALLOUT_SLOT_ICON`] slot | [`render_callout`] |
//! | `container` | `card` ([`CONTAINER_STYLE_CARD`]): related content in a bordered container, with the slots [`CARD_SLOTS`] around its main content | [`render_card`] |
//! | `container` | `page` ([`CONTAINER_STYLE_PAGE`]): a whole application page, with the slots [`PAGE_SLOTS`] around its main content | [`render_page_layout`] |
//! | `container` | `scroller` ([`CONTAINER_STYLE_SCROLLER`]): content that scrolls, with shadows where there is more | [`render_scroller`] |
//! | `numberInput` | `spinner` ([`NUMBER_INPUT_STYLE_SPINNER`]): a number, typed in or stepped, as a native input | [`render_number_input`] |
//! | `numberInput` | `slider` ([`NUMBER_INPUT_STYLE_SLIDER`]): a number, dragged along a track, as a native range input | [`render_slider`] |
//! | `pagenum` | `pagination` ([`PAGE_NUM_STYLE_PAGINATION`]): the current page, with buttons for going to the others below it | [`render_pagination`] |
//! | `selection+` | `radio` ([`SELECTION_GROUP_STYLE_RADIO`]): native radio buttons, of which one is picked | [`render_radio_group`] |
//! | `selection+` | `segmented` ([`SELECTION_GROUP_STYLE_SEGMENTED`]): buttons joined together, of which one is picked | [`render_segmented_group`] |
//! | `selection` | `radio` ([`SELECTION_STYLE_RADIO`]): a native radio button | [`render_radio`] |
//! | `selection` | `segmented` ([`SELECTION_STYLE_SEGMENTED`]): a button joined to the others | [`render_segmented`] |
//! | `selection+` | `tabs` ([`SELECTION_GROUP_STYLE_TABS`]): a row of tabs, of which one is selected, without panels | [`render_tab_group`] |
//! | `selection` | `tabs` ([`SELECTION_STYLE_TABS`]): a tab | [`render_tab`] |
//! | `stringInput` | [`INPUT_STYLES`]: the input's type, as in `text` ([`STRING_INPUT_STYLE_TEXT`]) or `password`, as a native input in Web Awesome's style | [`render_input`] |
//! | `stringInput` | `multiline` ([`STRING_INPUT_STYLE_MULTILINE`]): text of more than one line, as a native text area | [`render_textarea`] |
//! | `expander+` | `accordion` ([`EXPANDER_GROUP_STYLE_ACCORDION`]): a stack of sections that expand and collapse | [`render_accordion`] |
//! | `expander` | `accordion` ([`EXPANDER_STYLE_ACCORDION`]): a section of an accordion | [`render_accordion_item`] |
//! | `expander` | `details` ([`EXPANDER_STYLE_DETAILS`]): a summary that the user expands to show the content under it | [`render_details`] |
//! | `expander` | `dialog` ([`EXPANDER_STYLE_DIALOG`]): a modal window, shown while it is expanded, which only the application opens and closes | [`render_dialog`] |
//! | `expander` | `drawer` ([`EXPANDER_STYLE_DRAWER`]): a panel that slides in from a side of the window, shown while it is expanded, which only the application opens and closes | [`render_drawer`] |
//!
//! # Icons
//!
//! An `icon` element's style is the name of its icon, which is drawn from an SVG file
//! that comes with the app, so that the app works offline.  [`register_widgets`]
//! registers the [`VENDORED_ICONS`]: about a hundred of Font Awesome Free's icons
//! (version [`FONTAWESOME_VERSION`]), chosen for messaging apps, document editors, and
//! IDEs, each with a constant, like [`ICON_PAPER_PLANE`].  An icon whose name isn't
//! registered is reported to the host's error reporter, and renders nothing.
//!
//! An app registers the other icons it uses with [`register_icon`], each with its SVG
//! file as one of the app's own assets:
//!
//! 1. Find the icon on [Font Awesome](https://fontawesome.com/search?ic=free) (among the
//!    free icons, unless the app has a Pro license), and download its SVG file from
//!    the icon's page.  The `svgs` folder of the `@fortawesome/fontawesome-free` npm
//!    package has all the free icons' files too.
//! 2. Put the file in the app's assets: `assets/icons/rocket.svg`, say.
//! 3. Register it with the host, as a Dioxus asset, after the widgets:
//!
//! ```ignore
//! retrace_dioxus_webawesome::register_widgets(&mut host);
//! retrace_dioxus_webawesome::register_icon(&mut host, "rocket", asset!("/assets/icons/rocket.svg"));
//! ```
//!
//! Then `ds.icon(site, "rocket")` shows it.  Any SVG file can be an icon, such as one of
//! the app's own design.  An icon is drawn in the text's color where its shapes are
//! filled with `currentColor`, as Font Awesome's are.
//!
//! Font Awesome Free's icons are licensed under the Creative Commons Attribution 4.0
//! license, which requires attribution: Font Awesome's SVG files carry it in a
//! comment.  See [Font Awesome's license](https://fontawesome.com/license/free).  The
//! vendored icons come with the license, in the crate's `vendor/icons` folder.
//!
//! [Web Awesome]: https://webawesome.com

mod assets;
mod icon;
// The widgets generated from the mappings in `mappings`, by the `generate_widgets`
// example: everything in it is re-exported as the crate's own.
mod mapped;

pub use assets::*;
pub use icon::*;
pub use mapped::*;

use std::fmt;

use retrace_core::IFACE_ICON;
use retrace_dioxus::DioxusAppRegistration;

/// Register every widget in the crate, for all of its styles, with `registration` (a
/// [`DioxusAppUiHost`](retrace_dioxus::DioxusAppUiHost), say), and the
/// [`VENDORED_ICONS`], and install the parts of Web Awesome that they use: its theme,
/// and each widget's component, with the crate's stylesheet for the app around them, and
/// its script that reports the components' events through the presenter's
/// [DOM event channel](retrace_dioxus::dom_events).
pub fn register_widgets(registration: &mut dyn DioxusAppRegistration) {
    assets::install_theme(registration);
    assets::install_events(registration);
    mapped::register(registration);
    for (name, _) in VENDORED_ICONS {
        register_icon(registration, name, icon::vendored_icon_url(name));
    }
}

/// Register the icon `name`, drawn from the SVG file at the URL `svg`, with
/// `registration`, replacing any icon registered with that name before: an
/// [`icon`](IFACE_ICON) element whose style is `name` is then rendered as a
/// [`<wa-icon>`](render_icon) of the file.  `svg` is usually one of the app's assets,
/// `asset!("/assets/icons/rocket.svg")`, say: see [the icons](crate#icons) for how to
/// get Font Awesome's.  This installs the module of `<wa-icon>` too.
pub fn register_icon(
    registration: &mut dyn DioxusAppRegistration,
    name: &str,
    svg: impl fmt::Display,
) {
    assets::install_component(registration, "icon");
    registration.register(IFACE_ICON, name, icon::icon_renderer(svg.to_string()));
}
