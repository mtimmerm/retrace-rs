//! The root of an app's element tree: the windows, stacked in the app's area.
//!
//! See the crate documentation for an overview.

use dioxus::prelude::*;
use retrace::SLOT_MAIN;

use crate::element::ElementRef;
use crate::windows::{clicked, key_pressed, title};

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
/// listens for them.  Its [`title`](retrace::PROP_TITLE) is the document's title, which
/// on the desktop is the window's.  On the desktop, with this crate's `desktop` feature,
/// the user's attempt to close the window is a request to close the root
/// ([`INPUT_REMOVE`](retrace::INPUT_REMOVE)) when the renderer listens for it; the app
/// closes when the renderer says so.
pub(crate) fn render_app_root(
    _iface: &str,
    _style: &str,
    element: ReadSignal<ElementRef>,
) -> Element {
    #[cfg(feature = "desktop")]
    if try_consume_context::<dioxus::desktop::DesktopContext>().is_some() {
        crate::desktop::use_close_requests(element);
    }
    let element = element();
    let title = title(&element);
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
            class: "retrace-app-root",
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
