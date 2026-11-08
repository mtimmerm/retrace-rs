//! The frame around an input control: its label, help text, and error message.
//!
//! Every input widget (Boolean, number, string, and selection option) has the same
//! slots around its control: a [`label`](SLOT_LABEL), [`help`](SLOT_HELP) text, and an
//! [`error`](SLOT_ERROR) message, shown as text.  [`FieldParts`] gathers them, with the
//! element's [`required`](PROP_REQUIRED) flag, and lays them out around the control
//! according to the element's `label_pos` property.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use retrace::standard_elements::{PROP_REQUIRED, SLOT_ERROR, SLOT_HELP, SLOT_LABEL};

use super::text::{longest_line, render_wrapped, slot_text, wrapped_height, wrapped_width};
use super::theme::Theme;
use crate::constraints::{SizeConstraint, covering};
use crate::widget::ElementWidgetBase;

/// The property in which an application can say where an input's label goes:
/// `"top"`, `"left"`, or `"right"`.
pub const PROP_LABEL_POS: &str = "label_pos";

/// Where an input's label goes relative to its control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelPos {
    /// Above the control.
    Top,
    /// On the same rows, to the left.
    Left,
    /// On the same rows, to the right.
    Right,
}

impl LabelPos {
    /// The position given in the element's [`label_pos`](PROP_LABEL_POS) property, or
    /// `default` if it is unset or unrecognized.
    pub fn of(base: &ElementWidgetBase, default: LabelPos) -> LabelPos {
        match base.prop(PROP_LABEL_POS).as_str().map(str::trim) {
            Some("top") => LabelPos::Top,
            Some("left") => LabelPos::Left,
            Some("right") => LabelPos::Right,
            _ => default,
        }
    }
}

/// The text around an input's control, gathered from the element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldParts {
    /// The label, with the required marker appended when the input is required.
    pub label: String,
    /// The help text.
    pub help: String,
    /// The error message.
    pub error: String,
    /// Where the label goes.
    pub pos: LabelPos,
}

/// Where the parts of a field were laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldAreas {
    /// The label's area.
    pub label: Rect,
    /// The control's area.
    pub control: Rect,
    /// The help text's area.
    pub help: Rect,
    /// The error message's area.
    pub error: Rect,
}

impl FieldParts {
    /// Gather the parts from `base`, with the label where its `label_pos` property says
    /// or `default_pos`.
    pub fn of(base: &ElementWidgetBase, theme: &Theme, default_pos: LabelPos) -> Self {
        let mut label = slot_text(base, SLOT_LABEL);
        if !label.is_empty() && base.prop(PROP_REQUIRED).as_bool().unwrap_or(false) {
            label.push_str(theme.symbols.required);
        }
        Self {
            label,
            help: slot_text(base, SLOT_HELP),
            error: slot_text(base, SLOT_ERROR),
            pos: LabelPos::of(base, default_pos),
        }
    }

    /// The columns a label beside the control takes, including the space between
    /// them: none when the label is above or empty.
    fn side_label_width(&self) -> u16 {
        if self.pos == LabelPos::Top || self.label.is_empty() {
            0
        } else {
            longest_line(&self.label).saturating_add(1)
        }
    }

    /// The field's width constraint around a control with constraint `control`.
    pub fn width(&self, control: SizeConstraint) -> SizeConstraint {
        let (beside, control) = match self.pos {
            LabelPos::Top => (wrapped_width(&self.label), control),
            LabelPos::Left => (
                SizeConstraint::fixed(0),
                control.with_margin(self.side_label_width(), 0),
            ),
            LabelPos::Right => (
                SizeConstraint::fixed(0),
                control.with_margin(0, self.side_label_width()),
            ),
        };
        covering(&[
            beside,
            control,
            wrapped_width(&self.help),
            wrapped_width(&self.error),
        ])
    }

    /// The field's height constraint at `width`, around a control whose height
    /// constraint at a given width `control_height` gives.
    pub fn height(
        &self,
        width: u16,
        control_height: impl FnOnce(u16) -> SizeConstraint,
    ) -> SizeConstraint {
        let below =
            wrapped_height(&self.help, width).saturating_add(wrapped_height(&self.error, width));
        match self.pos {
            LabelPos::Top => {
                let label = wrapped_height(&self.label, width);
                control_height(width).with_margin(label, below)
            }
            LabelPos::Left | LabelPos::Right => {
                let control = control_height(width.saturating_sub(self.side_label_width()));
                control.with_margin(0, below)
            }
        }
    }

    /// Where the parts go within `area`: the help and error below, the label above or
    /// beside, and the control in what is left, at most `control_width` wide when the
    /// label is beside it (a control that fills its line passes `u16::MAX`).
    pub fn areas(&self, area: Rect, control_width: u16) -> FieldAreas {
        let help_h = wrapped_height(&self.help, area.width).min(area.height);
        let error_h = wrapped_height(&self.error, area.width).min(area.height - help_h);
        let error = Rect::new(area.x, area.bottom() - error_h, area.width, error_h);
        let help = Rect::new(area.x, error.y - help_h, area.width, help_h);
        let upper = Rect::new(area.x, area.y, area.width, help.y - area.y);
        let (label, control) = match self.pos {
            LabelPos::Top => {
                let label_h = wrapped_height(&self.label, upper.width).min(upper.height);
                (
                    Rect::new(upper.x, upper.y, upper.width, label_h),
                    Rect::new(
                        upper.x,
                        upper.y + label_h,
                        upper.width,
                        upper.height - label_h,
                    ),
                )
            }
            LabelPos::Left => {
                let label_w = self.side_label_width().min(upper.width);
                (
                    Rect::new(
                        upper.x,
                        upper.y,
                        label_w.saturating_sub(1),
                        upper.height.min(1),
                    ),
                    Rect::new(
                        upper.x + label_w,
                        upper.y,
                        upper.width - label_w,
                        upper.height,
                    ),
                )
            }
            LabelPos::Right => {
                // The control keeps its width; a label that doesn't fit is cut.
                let control_w = control_width.min(upper.width);
                let label_w = self.side_label_width().min(upper.width - control_w);
                (
                    Rect::new(
                        upper.x + control_w + 1.min(label_w),
                        upper.y,
                        label_w.saturating_sub(1),
                        upper.height.min(1),
                    ),
                    Rect::new(upper.x, upper.y, control_w, upper.height),
                )
            }
        };
        FieldAreas {
            label,
            control,
            help,
            error,
        }
    }

    /// Draw the label, help, and error into their areas, and return the control's (see
    /// [`areas`](Self::areas) for `control_width`).
    pub fn render(
        &self,
        theme: &Theme,
        area: Rect,
        buf: &mut Buffer,
        enabled: bool,
        control_width: u16,
    ) -> Rect {
        let areas = self.areas(area, control_width);
        let label_style = if enabled { theme.text } else { theme.dim };
        render_wrapped(&self.label, areas.label, buf, label_style);
        render_wrapped(&self.help, areas.help, buf, theme.dim);
        render_wrapped(&self.error, areas.error, buf, theme.error);
        areas.control
    }
}
