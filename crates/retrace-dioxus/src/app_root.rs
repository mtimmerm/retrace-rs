//! The root of an app's element tree: the windows, stacked in the app's area.
//!
//! See the crate documentation for an overview.

use dioxus::prelude::*;
use retrace_core::SLOT_MAIN;

use crate::element::ElementRef;
use crate::focus::take_focus_on_request;
use crate::windows::{clicked, key_pressed, title};

/// The class of the root's HTML element, which the root's [`class`](crate::PROP_CLASS)
/// property adds to.  A desktop popup's window has an element with the same classes
/// around its content, so that what styles the app styles it too.
pub(crate) const APP_ROOT_CLASS: &str = "retrace-app-root";

/// The root element, which its renderer provides as context to everything in the app,
/// for what reads its properties outside of its own element, like desktop popups'
/// windows.
#[derive(Clone, Copy)]
#[cfg_attr(not(feature = "desktop"), expect(dead_code))]
pub(crate) struct AppRoot(pub(crate) ReadSignal<ElementRef>);

/// The style of each window's layer: the whole app area, with the window centered in
/// it.
const LAYER_STYLE: &str = "position: absolute; inset: 0; display: flex; \
    justify-content: center; align-items: center;";

/// The renderer of the root element, which the presenter provides: the items in its
/// main slot are the app's windows.  They are stacked, the last on top, each in a layer
/// that covers the app's area with the window centered in it.  The layers under the top
/// one are inert, so only the top window takes input.
///
/// The root is a window itself.  It takes the focus when it is mounted, so that key
/// presses reach it, and the clicks and key presses that its windows let through are
/// its own: it reports them like a [panel](crate::render_panel), when the app's renderer
/// listens for them.  Its [`title`](retrace_core::PROP_TITLE) is the document's title, which
/// on the desktop is the window's.  Its [`class`](crate::PROP_CLASS) is added to the classes of
/// its HTML element, and of desktop popups' windows.  On the desktop, with this crate's `desktop` feature,
/// the user's attempt to close the window is a request to close the root
/// ([`INPUT_REMOVE`](retrace_core::INPUT_REMOVE)) when the renderer listens for it; the app
/// closes when the renderer says so.  There, when the host [runs](retrace_core::ElementUiHost::run)
/// the app, its initial [`size`](crate::PROP_SIZE), if it has one, is the initial size of
/// the window's content area.
pub(crate) fn render_app_root(
    _iface: &str,
    _style: &str,
    element: ReadSignal<ElementRef>,
) -> Element {
    #[cfg(feature = "desktop")]
    if try_consume_context::<dioxus::desktop::DesktopContext>().is_some() {
        crate::desktop::use_close_requests(element);
    }
    use_context_provider(|| AppRoot(element));
    let element = element();
    take_focus_on_request(&element);
    let title = title(&element);
    let class = element.classes(APP_ROOT_CLASS);
    let windows = element
        .slot(SLOT_MAIN)
        .iter_keyed()
        .collect::<Result<Vec<_>, _>>()?;
    let top = windows.len().saturating_sub(1);
    let (clicks, keys) = (element.clone(), element.clone());
    rsx! {
        if !title.is_empty() {
            document::Title { "{title}" }
        }
        div {
            class,
            "data-retrace-id": "{element.id()}",
            style: "position: absolute; inset: 0; outline: none;",
            tabindex: "0",
            onmounted: move |event| async move {
                let _ = event.set_focus(true).await;
            },
            onclick: move |event| clicked(&clicks, event),
            onkeydown: move |event| key_pressed(&keys, event),
            for (index , window) in windows.into_iter().enumerate() {
                div {
                    key: "{window.key.as_deref().unwrap_or_default()}",
                    class: "retrace-window",
                    style: LAYER_STYLE,
                    // Present on every layer but the top one, and absent on that one:
                    // Dioxus's browser interpreter doesn't know that `inert` is a boolean
                    // attribute, so `false` would set it, as "false", which still counts.
                    inert: (index != top).then_some("true"),
                    {window}
                }
            }
        }
    }
}
