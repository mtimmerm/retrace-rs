//! The gallery's demos: one for each kind of element that the design system has
//! widgets for, by category.
//!
//! Each demo is a component: a struct implementing [`EncapsulatedComponent`], made with
//! the design system it builds with.  A component is a factory: its `at` method puts UI
//! at a site, and since the component is shared, it holds no state of the UI it makes.
//! A demo with state of its own puts a component *instance* at the site, which holds
//! the state, like the [`button`] demo's click counts.

mod block_box;
mod breadcrumb;
mod button;
mod checkbox;
mod columns;
mod div_span_button;
mod hero;
mod icon;
mod level;
mod media;
mod message;
mod modal;
mod navbar;
mod notification;
mod number_input;
mod page_layout;
mod pagination;
mod panel;
mod progress;
mod radio;
mod tabs;
mod tag;
mod text_input;
mod typography;

use std::sync::Arc;

use retrace_core::EncapsulatedComponent;

use crate::design_system::AppDS;

/// The choices of a colored element's color: Bulma's colors, and `default`, its own.
pub const COLORS: [&str; 11] = [
    "default", "white", "light", "dark", "black", "text", "primary", "info", "success", "warning",
    "danger",
];

/// The style, in `styles`, of a colored element in `color`, one of [`COLORS`]: a
/// colored element's styles are the plain one, and then one for each color, in order.
pub fn colored(styles: &[&'static str], color: &str) -> &'static str {
    let index = COLORS.iter().position(|c| *c == color).unwrap_or(0);
    styles.get(index).copied().unwrap_or(styles[0])
}

/// Blank `slot` when `text` is empty, and otherwise put `text` in it: a slot keeps its
/// content until the build changes it.
pub fn text_or_blank(slot: retrace_core::SiteRef, text: &str) {
    if text.is_empty() {
        slot.blank();
    } else {
        slot.text(text);
    }
}

/// A demo of the gallery.
pub struct Demo {
    /// The demo's key, which identifies it in the app's state, and in the IDs of its
    /// item in the navigation.
    pub key: &'static str,
    /// The demo's name, shown in the navigation, and as its page's title.
    pub name: &'static str,
    /// The component that builds the demo.
    pub component: Arc<dyn EncapsulatedComponent>,
}

/// The gallery's demos, in navigation order, by category: each category's name, and
/// its demos, each with the component that builds it with the design system `ds`.  The
/// categories are the kinds of element interface the demos show, with an interface's
/// groups (like `button+`) with its members (`button`), and the demos in each are in
/// alphabetical order.  A category without demos yet is shown in the navigation, but
/// empty.
pub fn categories(ds: &Arc<AppDS>) -> Vec<(&'static str, Vec<Demo>)> {
    vec![
        // `display`, `icon`, `image`, and the formatters, which show what they're given.
        (
            "Displays",
            vec![
                Demo {
                    key: "icon",
                    name: "Icon",
                    component: Arc::new(icon::IconDemo::new(ds.clone())),
                },
                Demo {
                    key: "progress",
                    name: "Progress bar",
                    component: Arc::new(progress::ProgressDemo::new(ds.clone())),
                },
            ],
        ),
        // `container`, `container+`, and `list`.
        (
            "Containers",
            vec![
                Demo {
                    key: "block-box",
                    name: "Block and box",
                    component: Arc::new(block_box::BlockBoxDemo::new(ds.clone())),
                },
                Demo {
                    key: "columns",
                    name: "Columns",
                    component: Arc::new(columns::ColumnsDemo::new(ds.clone())),
                },
                Demo {
                    key: "hero",
                    name: "Hero",
                    component: Arc::new(hero::HeroDemo::new(ds.clone())),
                },
                Demo {
                    key: "level",
                    name: "Level",
                    component: Arc::new(level::LevelDemo::new(ds.clone())),
                },
                Demo {
                    key: "media",
                    name: "Media object",
                    component: Arc::new(media::MediaDemo::new(ds.clone())),
                },
                Demo {
                    key: "message",
                    name: "Message",
                    component: Arc::new(message::MessageDemo::new(ds.clone())),
                },
                Demo {
                    key: "navbar",
                    name: "Navbar",
                    component: Arc::new(navbar::NavbarDemo::new(ds.clone())),
                },
                Demo {
                    key: "notification",
                    name: "Notification",
                    component: Arc::new(notification::NotificationDemo::new(ds.clone())),
                },
                Demo {
                    key: "page-layout",
                    name: "Section, container, and footer",
                    component: Arc::new(page_layout::PageLayoutDemo::new(ds.clone())),
                },
                Demo {
                    key: "tag",
                    name: "Tag",
                    component: Arc::new(tag::TagDemo::new(ds.clone())),
                },
                Demo {
                    key: "typography",
                    name: "Typography",
                    component: Arc::new(typography::TypographyDemo::new(ds.clone())),
                },
            ],
        ),
        // `button` and `button+`.
        (
            "Buttons",
            vec![
                Demo {
                    key: "breadcrumb",
                    name: "Breadcrumb",
                    component: Arc::new(breadcrumb::BreadcrumbDemo::new(ds.clone())),
                },
                Demo {
                    key: "button",
                    name: "Button",
                    component: Arc::new(button::ButtonDemo::new(ds.clone())),
                },
                Demo {
                    key: "div-span-button",
                    name: "Div and span button",
                    component: Arc::new(div_span_button::DivSpanButtonDemo::new(ds.clone())),
                },
                Demo {
                    key: "panel",
                    name: "Panel",
                    component: Arc::new(panel::PanelDemo::new(ds.clone())),
                },
            ],
        ),
        // `boolean`, `number`, `string`, and `selection` and `selection+`.
        (
            "Inputs",
            vec![
                Demo {
                    key: "checkbox",
                    name: "Checkbox",
                    component: Arc::new(checkbox::CheckboxDemo::new(ds.clone())),
                },
                Demo {
                    key: "number-input",
                    name: "Number input",
                    component: Arc::new(number_input::NumberInputDemo::new(ds.clone())),
                },
                Demo {
                    key: "radio",
                    name: "Radio",
                    component: Arc::new(radio::RadioDemo::new(ds.clone())),
                },
                Demo {
                    key: "slider",
                    name: "Slider",
                    component: Arc::new(number_input::SliderDemo::new(ds.clone())),
                },
                Demo {
                    key: "tabs",
                    name: "Tabs",
                    component: Arc::new(tabs::TabsDemo::new(ds.clone())),
                },
                Demo {
                    key: "text-input",
                    name: "Text input",
                    component: Arc::new(text_input::TextInputDemo::new(ds.clone())),
                },
            ],
        ),
        // `expander` and `expander+`.
        (
            "Expanders",
            vec![Demo {
                key: "modal",
                name: "Modal",
                component: Arc::new(modal::ModalDemo::new(ds.clone())),
            }],
        ),
        // `pagenum`.
        (
            "Pages",
            vec![Demo {
                key: "pagination",
                name: "Pagination",
                component: Arc::new(pagination::PaginationDemo::new(ds.clone())),
            }],
        ),
    ]
}
