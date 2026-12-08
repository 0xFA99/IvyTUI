use ratatui::layout::Position;

#[derive(Debug, Default)]
pub struct App {
    pub(crate) counter: u8,
    pub(crate) exit: bool,
    pub(crate) mouse_pos: Option<Position>,
    pub(crate) input: String
}

impl App
{
    pub(crate) fn exit(&mut self) {
        self.exit = true;
    }

    pub(crate) fn increment_counter(&mut self) {
        self.counter = self.counter.saturating_add(1);
    }

    pub(crate) fn decrement_counter(&mut self) {
        self.counter = self.counter.saturating_sub(1);
    }

    pub(crate) fn set_mouse_pos(&mut self, column: u16, row: u16) {
        self.mouse_pos = Some(Position::new(column, row));
    }

    pub(crate) fn push_char(&mut self, c: char) {
        self.input.push(c);
    }

    pub(crate) fn pop_char(&mut self) {
        self.input.pop();
    }

    pub(crate) fn submit_input(&mut self) {
        if !self.input.is_empty() {
            // TODO: send input to list chat
            self.input.clear();
        }
    }
}
