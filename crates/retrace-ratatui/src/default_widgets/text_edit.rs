//! Text editing for the string and number inputs: the text, the cursor, and the keys
//! that edit it.

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Rect};
use ratatui::style::Style;

/// What a key press did to a [`TextEdit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Nothing: the key isn't one the editor handles.
    Ignored,
    /// The cursor moved.
    Moved,
    /// The text changed.
    Changed,
}

/// An editable text with a cursor, on one line or several.
///
/// The cursor is a row and a column counted in characters.  Rendering scrolls the text
/// so that the cursor is visible, and remembers the scroll so that the cursor can be
/// placed afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    lines: Vec<String>,
    row: usize,
    col: usize,
    multiline: bool,
    scroll_row: usize,
    scroll_col: usize,
}

impl TextEdit {
    /// An empty editor, on one line unless `multiline`.
    pub fn new(multiline: bool) -> Self {
        Self {
            lines: vec![String::new()],
            row: 0,
            col: 0,
            multiline,
            scroll_row: 0,
            scroll_col: 0,
        }
    }

    /// The text, with lines joined by newlines.
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    /// Whether there is no text at all.
    pub fn is_empty(&self) -> bool {
        self.lines.iter().all(String::is_empty)
    }

    /// Replace the text, leaving the cursor where it was if that is still within the
    /// text and otherwise at the end.
    pub fn set_text(&mut self, text: &str) {
        let (row, col) = (self.row, self.col);
        self.lines = if self.multiline {
            text.split('\n').map(str::to_owned).collect()
        } else {
            vec![text.replace('\n', " ")]
        };
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        if row < self.lines.len() && col <= self.line_len(row) {
            self.row = row;
            self.col = col;
        } else {
            self.row = self.lines.len() - 1;
            self.col = self.line_len(self.row);
        }
    }

    /// The number of characters on line `row`.
    fn line_len(&self, row: usize) -> usize {
        self.lines[row].chars().count()
    }

    /// The byte offset of character `col` on line `row`.
    fn byte_at(&self, row: usize, col: usize) -> usize {
        self.lines[row]
            .char_indices()
            .nth(col)
            .map_or(self.lines[row].len(), |(i, _)| i)
    }

    /// Apply a key press.
    pub fn handle_key(&mut self, key: &KeyEvent) -> Edit {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            KeyCode::Char(c) if !ctrl && !alt => {
                let at = self.byte_at(self.row, self.col);
                self.lines[self.row].insert(at, c);
                self.col += 1;
                Edit::Changed
            }
            KeyCode::Char('a') if ctrl => self.home(),
            KeyCode::Char('e') if ctrl => self.end(),
            KeyCode::Enter if self.multiline => {
                let at = self.byte_at(self.row, self.col);
                let rest = self.lines[self.row].split_off(at);
                self.lines.insert(self.row + 1, rest);
                self.row += 1;
                self.col = 0;
                Edit::Changed
            }
            KeyCode::Backspace => {
                if self.col > 0 {
                    let at = self.byte_at(self.row, self.col - 1);
                    self.lines[self.row].remove(at);
                    self.col -= 1;
                    Edit::Changed
                } else if self.row > 0 {
                    let line = self.lines.remove(self.row);
                    self.row -= 1;
                    self.col = self.line_len(self.row);
                    self.lines[self.row].push_str(&line);
                    Edit::Changed
                } else {
                    Edit::Moved
                }
            }
            KeyCode::Delete => {
                if self.col < self.line_len(self.row) {
                    let at = self.byte_at(self.row, self.col);
                    self.lines[self.row].remove(at);
                    Edit::Changed
                } else if self.row + 1 < self.lines.len() {
                    let line = self.lines.remove(self.row + 1);
                    self.lines[self.row].push_str(&line);
                    Edit::Changed
                } else {
                    Edit::Moved
                }
            }
            KeyCode::Left => {
                if self.col > 0 {
                    self.col -= 1;
                } else if self.row > 0 {
                    self.row -= 1;
                    self.col = self.line_len(self.row);
                }
                Edit::Moved
            }
            KeyCode::Right => {
                if self.col < self.line_len(self.row) {
                    self.col += 1;
                } else if self.row + 1 < self.lines.len() {
                    self.row += 1;
                    self.col = 0;
                }
                Edit::Moved
            }
            KeyCode::Up if self.multiline && self.row > 0 => {
                self.row -= 1;
                self.col = self.col.min(self.line_len(self.row));
                Edit::Moved
            }
            KeyCode::Down if self.multiline && self.row + 1 < self.lines.len() => {
                self.row += 1;
                self.col = self.col.min(self.line_len(self.row));
                Edit::Moved
            }
            KeyCode::Home => self.home(),
            KeyCode::End => self.end(),
            _ => Edit::Ignored,
        }
    }

    fn home(&mut self) -> Edit {
        self.col = 0;
        Edit::Moved
    }

    fn end(&mut self) -> Edit {
        self.col = self.line_len(self.row);
        Edit::Moved
    }

    /// Draw the text into `area` in `style`, scrolled so that the cursor is visible,
    /// with every character replaced by `mask` if one is given.
    pub fn render(&mut self, area: Rect, buf: &mut Buffer, style: Style, mask: Option<char>) {
        if area.is_empty() {
            return;
        }
        let width = usize::from(area.width);
        let height = usize::from(area.height);
        if self.col < self.scroll_col {
            self.scroll_col = self.col;
        } else if self.col >= self.scroll_col + width {
            self.scroll_col = self.col + 1 - width;
        }
        if self.row < self.scroll_row {
            self.scroll_row = self.row;
        } else if self.row >= self.scroll_row + height {
            self.scroll_row = self.row + 1 - height;
        }
        for (i, line) in self
            .lines
            .iter()
            .skip(self.scroll_row)
            .take(height)
            .enumerate()
        {
            let visible: String = line
                .chars()
                .skip(self.scroll_col)
                .take(width)
                .map(|c| mask.unwrap_or(c))
                .collect();
            buf.set_stringn(area.x, area.y + i as u16, &visible, width, style);
        }
    }

    /// Where the cursor is within `area`, after the last [`render`](Self::render) into
    /// an area of the same size.
    pub fn cursor(&self, area: Rect) -> Position {
        let x = (self.col.saturating_sub(self.scroll_col)) as u16;
        let y = (self.row.saturating_sub(self.scroll_row)) as u16;
        Position::new(
            area.x + x.min(area.width.saturating_sub(1)),
            area.y + y.min(area.height.saturating_sub(1)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(edit: &mut TextEdit, code: KeyCode) -> Edit {
        edit.handle_key(&KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn single_line_editing() {
        let mut edit = TextEdit::new(false);
        for c in "abc".chars() {
            assert_eq!(press(&mut edit, KeyCode::Char(c)), Edit::Changed);
        }
        assert_eq!(press(&mut edit, KeyCode::Left), Edit::Moved);
        assert_eq!(press(&mut edit, KeyCode::Backspace), Edit::Changed);
        assert_eq!(edit.text(), "ac");
        assert_eq!(press(&mut edit, KeyCode::Enter), Edit::Ignored);
        assert_eq!(press(&mut edit, KeyCode::Up), Edit::Ignored);
        assert_eq!(press(&mut edit, KeyCode::Home), Edit::Moved);
        assert_eq!(press(&mut edit, KeyCode::Delete), Edit::Changed);
        assert_eq!(edit.text(), "c");
        edit.set_text("new\nline");
        assert_eq!(edit.text(), "new line");
    }

    #[test]
    fn multi_line_editing_and_scrolling() {
        let mut edit = TextEdit::new(true);
        // The cursor starts at the beginning of the text.
        edit.set_text("one\ntwo");
        assert_eq!(press(&mut edit, KeyCode::Up), Edit::Ignored);
        assert_eq!(press(&mut edit, KeyCode::Down), Edit::Moved);
        assert_eq!(press(&mut edit, KeyCode::End), Edit::Moved);
        assert_eq!(press(&mut edit, KeyCode::Up), Edit::Moved);
        assert_eq!(press(&mut edit, KeyCode::Enter), Edit::Changed);
        assert_eq!(edit.text(), "one\n\ntwo");
        assert_eq!(press(&mut edit, KeyCode::Backspace), Edit::Changed);
        assert_eq!(press(&mut edit, KeyCode::Right), Edit::Moved);
        assert_eq!(press(&mut edit, KeyCode::Down), Edit::Ignored);

        let area = Rect::new(0, 0, 2, 1);
        let mut buf = Buffer::empty(area);
        edit.render(area, &mut buf, Style::new(), None);
        // The cursor is on "two" at column 0, which scrolls into the one-row area.
        assert_eq!(buf[(0, 0)].symbol(), "t");
        assert_eq!(edit.cursor(area), Position::new(0, 0));
        press(&mut edit, KeyCode::End);
        edit.render(area, &mut buf, Style::new(), Some('*'));
        assert_eq!(buf[(0, 0)].symbol(), "*");
        assert_eq!(edit.cursor(area), Position::new(1, 0));
    }
}
