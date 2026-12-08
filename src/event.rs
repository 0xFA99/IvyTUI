use std::io;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, MouseEventKind};
use crate::app::App;

pub(crate) fn handle_events(app: &mut App) -> io::Result<()>
{
    match event::read()?
    {
        Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
            handle_key_event(app, key_event);
        }

        Event::Mouse(mouse_event) => {
            if matches!(mouse_event.kind, MouseEventKind::Moved) {
                app.set_mouse_pos(mouse_event.column, mouse_event.row);
            }
        }
        _ => {}
    }

    Ok(())
}

fn handle_key_event(app: &mut App, key_event: KeyEvent)
{
    match key_event.code
    {
        KeyCode::Esc => app.exit(),
        KeyCode::Char(c) => app.push_char(c),
        KeyCode::Backspace => app.pop_char(),
        KeyCode::Enter => app.submit_input(),
        _ => {}
    }
}
