//! The look shared by the default widgets: styles for each role and the symbols the
//! widgets draw with.

use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::border;

/// The styles and symbols the default widgets draw with.  Every factory registered by
/// [`register_default_widgets`](super::register_default_widgets) shares one theme; pass
/// another to
/// [`register_default_widgets_with_theme`](super::register_default_widgets_with_theme)
/// to change the look of them all.
///
/// Styles are patched over whatever the content was drawn with, so a role's style
/// normally sets only what distinguishes it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Theme {
    /// Ordinary text.
    pub text: Style,
    /// Secondary text: help, placeholders, disabled controls, dividers.
    pub dim: Style,
    /// Emphasis: links, selected options, and other things that stand out.
    pub accent: Style,
    /// Added to the control that has the keyboard focus.
    pub focus: Style,
    /// Error messages and invalid input.
    pub error: Style,
    /// Headings.
    pub heading: Style,
    /// Code and other literal text.
    pub code: Style,
    /// The selected option of a tab bar or segmented control.
    pub selected: Style,
    /// Borders and rules.
    pub border: Style,
    /// The editable area of a text or number input.
    pub input: Style,
    /// The symbols the widgets draw with.
    pub symbols: Symbols,
}

/// The symbols the default widgets draw with.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Symbols {
    /// A checked check box, between its brackets.
    pub checked: &'static str,
    /// An unchecked check box, between its brackets.
    pub unchecked: &'static str,
    /// A check box with no value, between its brackets.
    pub indeterminate: &'static str,
    /// A selected radio button.
    pub radio_on: &'static str,
    /// An unselected radio button.
    pub radio_off: &'static str,
    /// The knob of a switch that is on.
    pub switch_on: &'static str,
    /// The knob of a switch that is off.
    pub switch_off: &'static str,
    /// The knob of a switch with no value.
    pub switch_unset: &'static str,
    /// The marker of an expander whose content is shown.
    pub expanded: &'static str,
    /// The marker of an expander whose content is hidden.
    pub collapsed: &'static str,
    /// The bullet of a list item.
    pub bullet: &'static str,
    /// Appended to the label of a required input.
    pub required: &'static str,
    /// The control that goes to the previous page or value.
    pub prev: &'static str,
    /// The control that goes to the next page or value.
    pub next: &'static str,
    /// The current page, among the dots of a pager.
    pub dot_on: &'static str,
    /// Another page, among the dots of a pager.
    pub dot_off: &'static str,
    /// The track of a slider.
    pub track: &'static str,
    /// The knob of a slider.
    pub knob: &'static str,
    /// The filled part of a gauge.
    pub filled: &'static str,
    /// A horizontal rule.
    pub rule: &'static str,
    /// A vertical rule.
    pub vrule: &'static str,
    /// The divider between tabs.
    pub tab_divider: &'static str,
    /// The end of the rule under a tab bar to the left of the open tab.
    pub tab_open_left: &'static str,
    /// The start of the rule under a tab bar to the right of the open tab.
    pub tab_open_right: &'static str,
    /// The border of boxes.
    pub border: border::Set<'static>,
    /// The border of panels.
    pub panel_border: border::Set<'static>,
    /// The border of multi-line text inputs.
    pub input_border: border::Set<'static>,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            text: Style::new(),
            dim: Style::new().fg(Color::DarkGray),
            accent: Style::new().fg(Color::Cyan),
            focus: Style::new().add_modifier(Modifier::REVERSED),
            error: Style::new().fg(Color::Red),
            heading: Style::new().add_modifier(Modifier::BOLD),
            code: Style::new().fg(Color::Yellow),
            selected: Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            border: Style::new().fg(Color::DarkGray),
            input: Style::new().add_modifier(Modifier::UNDERLINED),
            symbols: Symbols::default(),
        }
    }
}

impl Default for Symbols {
    fn default() -> Self {
        Self {
            checked: "x",
            unchecked: " ",
            indeterminate: "-",
            radio_on: "●",
            radio_off: "○",
            switch_on: "●",
            switch_off: "○",
            switch_unset: "◌",
            expanded: "▾",
            collapsed: "▸",
            bullet: "•",
            required: "*",
            prev: "◀",
            next: "▶",
            dot_on: "●",
            dot_off: "○",
            track: "─",
            knob: "●",
            filled: "█",
            rule: "─",
            vrule: "│",
            tab_divider: "│",
            tab_open_left: "┘",
            tab_open_right: "└",
            border: border::PLAIN,
            panel_border: border::ROUNDED,
            input_border: border::PLAIN,
        }
    }
}
