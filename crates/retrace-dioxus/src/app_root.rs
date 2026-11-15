//! The root of an app's element tree: the windows, stacked in the app's area.
//!
//! See the crate documentation for an overview.

use dioxus::prelude::*;
use retrace::SLOT_MAIN;

use crate::element::ElementRef;
use crate::handler::DioxusElementHandler;

/// The style of each window's layer: the whole app area, with the window centered in
/// it.
const LAYER_STYLE: &str = "position: absolute; inset: 0; display: flex; \
    justify-content: center; align-items: center;";

/// The handler of the root element, which the presenter provides: the items in its main
/// slot are the app's windows.  They are stacked, the last on top, each in a layer that
/// covers the app's area with the window centered in it.  The layers under the top one
/// are inert, so only the top window takes input.
pub struct AppRoot;

impl DioxusElementHandler for AppRoot {
    fn render(&self, element: &ElementRef) -> Element {
        let windows = element
            .slot(SLOT_MAIN)
            .iter_keyed()
            .collect::<Result<Vec<_>, _>>()?;
        let top = windows.len().saturating_sub(1);
        rsx! {
            for (index , window) in windows.into_iter().enumerate() {
                div {
                    key: "{window.key.as_deref().unwrap_or_default()}",
                    class: "retrace-window",
                    style: LAYER_STYLE,
                    inert: index != top,
                    {window}
                }
            }
        }
    }
}
