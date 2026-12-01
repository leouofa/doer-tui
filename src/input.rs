use crossterm::event::KeyCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Insert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingOp {
    None,
    Delete,
    Replace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOutcome {
    /// Key was handled, text value did not change
    Handled,
    /// Key was handled and text value changed
    Changed,
    /// Esc pressed in Normal mode with no pending op
    CloseModal,
    /// Key was not handled by TextInput (e.g. Tab, Enter)
    Unhandled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextInput {
    pub value: String,
    /// Character index (not byte index)
    pub cursor: usize,
    pub mode: InputMode,
    pub pending: PendingOp,
}

impl Default for TextInput {
    fn default() -> Self {
        Self::new("")
    }
}

impl TextInput {
    pub fn new(initial: impl Into<String>) -> Self {
        let value = initial.into();
        let cursor = value.chars().count();
        Self {
            value,
            cursor,
            mode: InputMode::Insert,
            pending: PendingOp::None,
        }
    }

    pub fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }

    pub fn trim(&self) -> &str {
        self.value.trim()
    }

    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }

    fn byte_index(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map(|(i, _)| i)
            .unwrap_or(self.value.len())
    }

    fn clamp_normal_cursor(&mut self) {
        let len = self.char_len();
        if len == 0 {
            self.cursor = 0;
        } else if self.cursor >= len {
            self.cursor = len - 1;
        }
    }

    fn insert_char(&mut self, c: char) {
        let idx = self.byte_index(self.cursor);
        self.value.insert(idx, c);
        self.cursor += 1;
    }

    fn remove_char_at(&mut self, char_idx: usize) -> bool {
        let len = self.char_len();
        if char_idx >= len {
            return false;
        }
        let start = self.byte_index(char_idx);
        let end = self.byte_index(char_idx + 1);
        self.value.replace_range(start..end, "");
        true
    }

    fn remove_range(&mut self, start_char: usize, end_char: usize) -> bool {
        if start_char >= end_char {
            return false;
        }
        let len = self.char_len();
        let s = start_char.min(len);
        let e = end_char.min(len);
        if s >= e {
            return false;
        }
        let start_byte = self.byte_index(s);
        let end_byte = self.byte_index(e);
        self.value.replace_range(start_byte..end_byte, "");
        true
    }

    fn next_word_pos(&self, from: usize) -> usize {
        let chars: Vec<char> = self.value.chars().collect();
        let len = chars.len();
        if from >= len {
            return len;
        }
        let mut i = from;
        let is_word = |c: char| c.is_alphanumeric() || c == '_';

        if is_word(chars[i]) {
            while i < len && is_word(chars[i]) {
                i += 1;
            }
        } else if !chars[i].is_whitespace() {
            while i < len && !is_word(chars[i]) && !chars[i].is_whitespace() {
                i += 1;
            }
        }

        while i < len && chars[i].is_whitespace() {
            i += 1;
        }
        i
    }

    fn prev_word_pos(&self, from: usize) -> usize {
        let chars: Vec<char> = self.value.chars().collect();
        if from == 0 || chars.is_empty() {
            return 0;
        }
        let mut i = from.min(chars.len());
        let is_word = |c: char| c.is_alphanumeric() || c == '_';

        i = i.saturating_sub(1);
        while i > 0 && chars[i].is_whitespace() {
            i -= 1;
        }
        if is_word(chars[i]) {
            while i > 0 && is_word(chars[i - 1]) {
                i -= 1;
            }
        } else if !chars[i].is_whitespace() {
            while i > 0 && !is_word(chars[i - 1]) && !chars[i - 1].is_whitespace() {
                i -= 1;
            }
        }
        i
    }

    pub fn handle_key(&mut self, key: KeyCode) -> KeyOutcome {
        match self.mode {
            InputMode::Insert => self.handle_insert_key(key),
            InputMode::Normal => self.handle_normal_key(key),
        }
    }

    fn handle_insert_key(&mut self, key: KeyCode) -> KeyOutcome {
        match key {
            KeyCode::Esc => {
                self.mode = InputMode::Normal;
                self.pending = PendingOp::None;
                self.clamp_normal_cursor();
                KeyOutcome::Handled
            }
            KeyCode::Char(c) => {
                self.insert_char(c);
                KeyOutcome::Changed
            }
            KeyCode::Backspace => {
                if self.cursor > 0 && self.remove_char_at(self.cursor - 1) {
                    self.cursor -= 1;
                    KeyOutcome::Changed
                } else {
                    KeyOutcome::Handled
                }
            }
            KeyCode::Delete => {
                if self.remove_char_at(self.cursor) {
                    KeyOutcome::Changed
                } else {
                    KeyOutcome::Handled
                }
            }
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
                KeyOutcome::Handled
            }
            KeyCode::Right => {
                let len = self.char_len();
                if self.cursor < len {
                    self.cursor += 1;
                }
                KeyOutcome::Handled
            }
            KeyCode::Home => {
                self.cursor = 0;
                KeyOutcome::Handled
            }
            KeyCode::End => {
                self.cursor = self.char_len();
                KeyOutcome::Handled
            }
            _ => KeyOutcome::Unhandled,
        }
    }

    fn handle_normal_key(&mut self, key: KeyCode) -> KeyOutcome {
        // Handle pending operators first
        match self.pending {
            PendingOp::Replace => {
                self.pending = PendingOp::None;
                return match key {
                    KeyCode::Esc => KeyOutcome::Handled,
                    KeyCode::Char(c) => {
                        let len = self.char_len();
                        if self.cursor < len {
                            let start = self.byte_index(self.cursor);
                            let end = self.byte_index(self.cursor + 1);
                            let mut buf = [0u8; 4];
                            let s = c.encode_utf8(&mut buf);
                            self.value.replace_range(start..end, s);
                            KeyOutcome::Changed
                        } else {
                            KeyOutcome::Handled
                        }
                    }
                    _ => KeyOutcome::Handled,
                };
            }
            PendingOp::Delete => {
                self.pending = PendingOp::None;
                return match key {
                    KeyCode::Esc => KeyOutcome::Handled,
                    KeyCode::Char('d') => {
                        if self.value.is_empty() {
                            KeyOutcome::Handled
                        } else {
                            self.value.clear();
                            self.cursor = 0;
                            KeyOutcome::Changed
                        }
                    }
                    KeyCode::Char('w') => {
                        let end = self.next_word_pos(self.cursor);
                        if self.remove_range(self.cursor, end) {
                            self.clamp_normal_cursor();
                            KeyOutcome::Changed
                        } else {
                            KeyOutcome::Handled
                        }
                    }
                    KeyCode::Char('b') => {
                        let start = self.prev_word_pos(self.cursor);
                        if self.remove_range(start, self.cursor) {
                            self.cursor = start;
                            self.clamp_normal_cursor();
                            KeyOutcome::Changed
                        } else {
                            KeyOutcome::Handled
                        }
                    }
                    KeyCode::Char('$') | KeyCode::End => {
                        let len = self.char_len();
                        if self.remove_range(self.cursor, len) {
                            self.clamp_normal_cursor();
                            KeyOutcome::Changed
                        } else {
                            KeyOutcome::Handled
                        }
                    }
                    KeyCode::Char('0') | KeyCode::Home => {
                        if self.remove_range(0, self.cursor) {
                            self.cursor = 0;
                            KeyOutcome::Changed
                        } else {
                            KeyOutcome::Handled
                        }
                    }
                    _ => KeyOutcome::Handled,
                };
            }
            PendingOp::None => {}
        }

        match key {
            KeyCode::Esc => KeyOutcome::CloseModal,

            // Mode switching
            KeyCode::Char('i') => {
                self.mode = InputMode::Insert;
                KeyOutcome::Handled
            }
            KeyCode::Char('a') => {
                self.mode = InputMode::Insert;
                let len = self.char_len();
                if self.cursor < len {
                    self.cursor += 1;
                }
                KeyOutcome::Handled
            }
            KeyCode::Char('I') => {
                self.mode = InputMode::Insert;
                self.cursor = 0;
                KeyOutcome::Handled
            }
            KeyCode::Char('A') => {
                self.mode = InputMode::Insert;
                self.cursor = self.char_len();
                KeyOutcome::Handled
            }

            // Navigation
            KeyCode::Char('h') | KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
                KeyOutcome::Handled
            }
            KeyCode::Char('l') | KeyCode::Right => {
                let len = self.char_len();
                if self.cursor + 1 < len {
                    self.cursor += 1;
                }
                KeyOutcome::Handled
            }
            KeyCode::Char('0') | KeyCode::Home => {
                self.cursor = 0;
                KeyOutcome::Handled
            }
            KeyCode::Char('$') | KeyCode::End => {
                self.cursor = self.char_len().saturating_sub(1);
                KeyOutcome::Handled
            }
            KeyCode::Char('w') => {
                let len = self.char_len();
                let next = self.next_word_pos(self.cursor);
                if next < len {
                    self.cursor = next;
                } else {
                    self.cursor = len.saturating_sub(1);
                }
                KeyOutcome::Handled
            }
            KeyCode::Char('b') => {
                self.cursor = self.prev_word_pos(self.cursor);
                KeyOutcome::Handled
            }

            // Editing
            KeyCode::Char('x') | KeyCode::Delete => {
                if self.remove_char_at(self.cursor) {
                    self.clamp_normal_cursor();
                    KeyOutcome::Changed
                } else {
                    KeyOutcome::Handled
                }
            }
            KeyCode::Char('r') => {
                self.pending = PendingOp::Replace;
                KeyOutcome::Handled
            }
            KeyCode::Char('D') => {
                let len = self.char_len();
                if self.remove_range(self.cursor, len) {
                    self.clamp_normal_cursor();
                    KeyOutcome::Changed
                } else {
                    KeyOutcome::Handled
                }
            }
            KeyCode::Char('d') => {
                self.pending = PendingOp::Delete;
                KeyOutcome::Handled
            }

            _ => KeyOutcome::Unhandled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_mode_cursor_navigation_and_editing() {
        let mut inp = TextInput::new("ac");
        assert_eq!(inp.cursor, 2);

        assert_eq!(inp.handle_key(KeyCode::Left), KeyOutcome::Handled);
        assert_eq!(inp.cursor, 1);

        assert_eq!(inp.handle_key(KeyCode::Char('b')), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "abc");
        assert_eq!(inp.cursor, 2);

        assert_eq!(inp.handle_key(KeyCode::Home), KeyOutcome::Handled);
        assert_eq!(inp.cursor, 0);
        assert_eq!(inp.handle_key(KeyCode::Delete), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "bc");

        assert_eq!(inp.handle_key(KeyCode::End), KeyOutcome::Handled);
        assert_eq!(inp.cursor, 2);
        assert_eq!(inp.handle_key(KeyCode::Backspace), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "b");
    }

    #[test]
    fn test_utf8_safety() {
        let mut inp = TextInput::new("héllo");
        assert_eq!(inp.char_len(), 5);
        inp.handle_key(KeyCode::Home);
        inp.handle_key(KeyCode::Right);
        inp.handle_key(KeyCode::Right);
        assert_eq!(inp.cursor, 2);
        inp.handle_key(KeyCode::Char('!'));
        assert_eq!(inp.as_str(), "hé!llo");
    }

    #[test]
    fn test_vim_mode_switching_and_motions() {
        let mut inp = TextInput::new("hello world foo");
        assert_eq!(inp.handle_key(KeyCode::Esc), KeyOutcome::Handled);
        assert_eq!(inp.mode, InputMode::Normal);
        assert_eq!(inp.cursor, 14);

        inp.handle_key(KeyCode::Char('0'));
        assert_eq!(inp.cursor, 0);

        inp.handle_key(KeyCode::Char('w'));
        assert_eq!(inp.cursor, 6); // 'w' in world

        inp.handle_key(KeyCode::Char('w'));
        assert_eq!(inp.cursor, 12); // 'f' in foo

        inp.handle_key(KeyCode::Char('b'));
        assert_eq!(inp.cursor, 6);

        inp.handle_key(KeyCode::Char('$'));
        assert_eq!(inp.cursor, 14);

        inp.handle_key(KeyCode::Char('h'));
        assert_eq!(inp.cursor, 13);
        inp.handle_key(KeyCode::Char('l'));
        assert_eq!(inp.cursor, 14);

        // 'a' appends after cursor
        inp.handle_key(KeyCode::Char('a'));
        assert_eq!(inp.mode, InputMode::Insert);
        assert_eq!(inp.cursor, 15);

        inp.handle_key(KeyCode::Esc);
        inp.handle_key(KeyCode::Char('I'));
        assert_eq!(inp.mode, InputMode::Insert);
        assert_eq!(inp.cursor, 0);

        inp.handle_key(KeyCode::Esc);
        inp.handle_key(KeyCode::Char('A'));
        assert_eq!(inp.mode, InputMode::Insert);
        assert_eq!(inp.cursor, 15);
    }

    #[test]
    fn test_vim_normal_editing_operators() {
        let mut inp = TextInput::new("one two three");
        inp.handle_key(KeyCode::Esc);
        inp.handle_key(KeyCode::Char('0'));

        // x deletes char under cursor
        assert_eq!(inp.handle_key(KeyCode::Char('x')), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "ne two three");

        // r replaces char under cursor
        assert_eq!(inp.handle_key(KeyCode::Char('r')), KeyOutcome::Handled);
        assert_eq!(inp.pending, PendingOp::Replace);
        assert_eq!(inp.handle_key(KeyCode::Char('O')), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "Oe two three");

        // dw deletes word forward
        assert_eq!(inp.handle_key(KeyCode::Char('d')), KeyOutcome::Handled);
        assert_eq!(inp.handle_key(KeyCode::Char('w')), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "two three");

        // D deletes to end of line
        inp.handle_key(KeyCode::Char('w')); // 't' in three
        assert_eq!(inp.handle_key(KeyCode::Char('D')), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "two ");

        // db deletes word backward
        inp.handle_key(KeyCode::Char('$'));
        assert_eq!(inp.handle_key(KeyCode::Char('d')), KeyOutcome::Handled);
        assert_eq!(inp.handle_key(KeyCode::Char('b')), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), " ");

        // dd clears entire line
        assert_eq!(inp.handle_key(KeyCode::Char('d')), KeyOutcome::Handled);
        assert_eq!(inp.handle_key(KeyCode::Char('d')), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "");
        assert_eq!(inp.cursor, 0);
    }

    #[test]
    fn test_vim_d0_and_d_dollar_and_esc_close() {
        let mut inp = TextInput::new("abcdef");
        inp.handle_key(KeyCode::Esc);
        inp.handle_key(KeyCode::Char('0'));
        inp.handle_key(KeyCode::Char('l'));
        inp.handle_key(KeyCode::Char('l')); // cursor at 2 ('c')

        // d0 deletes to start
        inp.handle_key(KeyCode::Char('d'));
        assert_eq!(inp.handle_key(KeyCode::Char('0')), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "cdef");
        assert_eq!(inp.cursor, 0);

        // d$ deletes to end
        inp.handle_key(KeyCode::Char('l')); // cursor at 1 ('d')
        inp.handle_key(KeyCode::Char('d'));
        assert_eq!(inp.handle_key(KeyCode::Char('$')), KeyOutcome::Changed);
        assert_eq!(inp.as_str(), "c");

        // Esc cancels pending op first, then closes modal
        inp.handle_key(KeyCode::Char('d'));
        assert_eq!(inp.handle_key(KeyCode::Esc), KeyOutcome::Handled);
        assert_eq!(inp.pending, PendingOp::None);
        assert_eq!(inp.handle_key(KeyCode::Esc), KeyOutcome::CloseModal);
    }
}
