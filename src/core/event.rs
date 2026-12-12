pub(crate) fn tangani() {
    println!("Event ditangani secara internal!");
}

use crossterm::event::{KeyCode, KeyEventKind};
use crate::core::app::IvyTUI as App;

pub(crate) fn handle_events(app: &mut App) -> std::io::Result<()>
{
    match crossterm::event::read()?
    {
        crossterm::event::Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
           match key_event.code
           {
               KeyCode::Esc => app.exit(),
               _ => {}
           }
        }
        _ => {}
    }

    Ok(())
}