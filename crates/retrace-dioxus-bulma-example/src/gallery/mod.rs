//! The gallery's demos: one for each kind of element that the design system has
//! widgets for, by category.
//!
//! Each demo is a component: a struct implementing [`EncapsulatedComponent`], made with
//! the design system it builds with.  A component is a factory: its `at` method puts UI
//! at a site, and since the component is shared, it holds no state of the UI it makes.
//! A demo with state of its own puts a component *instance* at the site, which holds
//! the state, like the [`button`] demo's click counts.

mod button;
mod icon;
mod number_input;
mod text_input;
mod typography;

use std::sync::Arc;

use retrace_core::EncapsulatedComponent;

use crate::design_system::AppDS;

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
            vec![Demo {
                key: "icon",
                name: "Icon",
                component: Arc::new(icon::IconDemo::new(ds.clone())),
            }],
        ),
        // `container`, `container+`, and `list`.
        (
            "Containers",
            vec![Demo {
                key: "typography",
                name: "Typography",
                component: Arc::new(typography::TypographyDemo::new(ds.clone())),
            }],
        ),
        // `button` and `button+`.
        (
            "Buttons",
            vec![Demo {
                key: "button",
                name: "Button",
                component: Arc::new(button::ButtonDemo::new(ds.clone())),
            }],
        ),
        // `boolean`, `number`, `string`, and `selection` and `selection+`.
        (
            "Inputs",
            vec![
                Demo {
                    key: "number-input",
                    name: "Number input",
                    component: Arc::new(number_input::NumberInputDemo::new(ds.clone())),
                },
                Demo {
                    key: "slider",
                    name: "Slider",
                    component: Arc::new(number_input::SliderDemo::new(ds.clone())),
                },
                Demo {
                    key: "text-input",
                    name: "Text input",
                    component: Arc::new(text_input::TextInputDemo::new(ds.clone())),
                },
            ],
        ),
        // `expander` and `expander+`.
        ("Expanders", vec![]),
        // `pagenum`.
        ("Pages", vec![]),
    ]
}
