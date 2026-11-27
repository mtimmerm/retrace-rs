//! The default string inputs: a text field, a password field, and a multi-line editor.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Position, Rect};
use ratatui::widgets::{Block, Widget};
use retrace_core::{
    ElementId, ErrorReporter, IFACE_STRING_INPUT, INPUT_VALUE, MSG_FOCUS, PROP_VALUE, PropValue,
    SLOT_PLACEHOLDER,
};

use super::control::{Control, is_enabled, is_focusable};
use super::field::{FieldParts, LabelPos};
use super::spacing::{inner_area, inner_width, outer_height, outer_width};
use super::text::{render_line, slot_text};
use super::text_edit::{Edit, TextEdit};
use super::theme::Theme;
use crate::ElementWidgetControlContext;
use crate::constraints::SizeConstraint;
use crate::host::RatatuiUiHost;
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, FocusEvent,
    TerminalMetrics, WidgetEvent, WidgetInput,
};

/// The look of a [`StringInput`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StringInputVariant {
    /// One line of text, underlined.
    Text,
    /// One line of text shown as dots.
    Password,
    /// Several lines of text in a border; Enter starts a new line.
    Multiline,
}

impl StringInputVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "text" => Self::Text,
            "password" => Self::Password,
            "multiline" => Self::Multiline,
            _ => return None,
        })
    }
}

/// A string input: an editable text, its [`value`](PROP_VALUE) property, with the
/// label above it (unless the `label_pos` property says otherwise), the
/// [`placeholder`](SLOT_PLACEHOLDER) text shown dimmed while it is empty, and any help
/// and error text below.
///
/// While it has the focus the terminal cursor is in the text, printable keys type,
/// Backspace and Delete erase, the arrow keys, Home, and End move (Up and Down between
/// the lines of a multi-line editor, where Enter starts a line), and every change is
/// reported as the element's value if the application listens for it.  It can take the
/// focus when it is enabled and the application listens for anything.  It grows to the
/// width it is given, and a multi-line editor to the height too.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct StringInput {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: StringInputVariant,
    control: Control,
    edit: Mutex<TextEdit>,
}

impl StringInput {
    /// Create the input for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: StringInputVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
            control: Control::new(),
            edit: Mutex::new(TextEdit::new(variant == StringInputVariant::Multiline)),
        })
    }

    /// The current text.
    pub fn value(&self) -> String {
        self.edit.lock().text()
    }

    fn parts(&self) -> FieldParts {
        FieldParts::of(&self.base, &self.theme, LabelPos::Top)
    }

    /// The constraint of the control itself.
    fn control_width(&self) -> SizeConstraint {
        match self.variant {
            StringInputVariant::Text | StringInputVariant::Password => {
                SizeConstraint::new(8, u16::MAX, 1.0)
            }
            StringInputVariant::Multiline => SizeConstraint::new(12, u16::MAX, 1.0),
        }
    }

    fn control_height(&self) -> SizeConstraint {
        match self.variant {
            StringInputVariant::Text | StringInputVariant::Password => SizeConstraint::fixed(1),
            StringInputVariant::Multiline => SizeConstraint::new(5, u16::MAX, 1.0),
        }
    }

    /// The area the text is edited in when the element is rendered into `area`.
    fn text_area(&self, area: Rect) -> Rect {
        let control = self
            .parts()
            .areas(inner_area(&self.base, area), u16::MAX)
            .control;
        match self.variant {
            StringInputVariant::Multiline => Block::bordered().inner(control),
            _ => Rect::new(control.x, control.y, control.width, control.height.min(1)),
        }
    }
}

impl ElementWidgetImpl for StringInput {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn get_value(&self) -> Option<PropValue<'static>> {
        Some(PropValue::String(self.value()))
    }

    fn set_prop(&self, name: &str, value: &PropValue<'_>) -> bool {
        if name == PROP_VALUE {
            self.edit.lock().set_text(value.as_str().unwrap_or(""));
        }
        self.base.set_prop(name, value)
    }

    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let content = self.parts().width(self.control_width());
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let control = self.control_height();
            let content = self
                .parts()
                .height(inner_width(&self.base, width), |_| control);
            outer_height(&self.base, content)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let theme = &self.theme;
        let enabled = is_enabled(&self.base);
        let focused = enabled && self.control.is_focused();
        let inner = inner_area(&self.base, area);
        let control = self.parts().render(theme, inner, buf, enabled, u16::MAX);
        let text_area = match self.variant {
            StringInputVariant::Multiline => {
                let border = if focused { theme.accent } else { theme.border };
                let block = Block::bordered()
                    .border_set(theme.symbols.input_border)
                    .border_style(border);
                let text_area = block.inner(control);
                block.render(control, buf);
                text_area
            }
            _ => {
                let text_area =
                    Rect::new(control.x, control.y, control.width, control.height.min(1));
                buf.set_style(text_area, theme.input);
                text_area
            }
        };
        if text_area.is_empty() {
            return;
        }
        let style = if enabled { theme.text } else { theme.dim };
        let mut edit = self.edit.lock();
        if edit.is_empty() && !focused {
            let placeholder = slot_text(&self.base, SLOT_PLACEHOLDER);
            render_line(&placeholder, text_area, buf, theme.dim);
        } else {
            let mask = (self.variant == StringInputVariant::Password).then_some('•');
            edit.render(text_area, buf, style, mask);
        }
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        if !self.control.is_focused() || !is_enabled(&self.base) {
            return None;
        }
        let text_area = self.text_area(area);
        if text_area.is_empty() {
            return None;
        }
        Some(self.edit.lock().cursor(text_area))
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        if !is_enabled(&self.base) {
            return false;
        }
        let outcome = self.edit.lock().handle_key(&event.event);
        match outcome {
            Edit::Ignored => {}
            Edit::Moved => event.consume(),
            Edit::Changed => {
                let value = PropValue::from(self.value());
                self.base.store_prop(PROP_VALUE, &value);
                if self.base.listens_for(INPUT_VALUE) {
                    event.send(self.base.id(), WidgetInput::Value(INPUT_VALUE, value), true);
                } else {
                    event.consume();
                }
            }
        }
        false
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        self.control
            .handle_press(&self.base, is_focusable(&self.base), event);
        false
    }

    fn handle_control_message(
        &self,
        ctx: &mut ElementWidgetControlContext,
        name: &str,
        value: &PropValue<'_>,
    ) {
        let _ = value;
        if name == MSG_FOCUS && is_focusable(&self.base) {
            ctx.request_focus();
        }
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        self.control
            .handle_focus(&self.base, is_focusable(&self.base), event);
        false
    }
}

/// Register the string input styles: `text`, `password`, and `multiline`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("text", StringInputVariant::Text),
        ("password", StringInputVariant::Password),
        ("multiline", StringInputVariant::Multiline),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_STRING_INPUT,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                StringInput::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
