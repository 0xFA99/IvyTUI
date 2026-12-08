mod app;
mod event;
mod ui;

use std::io;
use ratatui::{DefaultTerminal, Frame};
use crate::app::App;
use crate::event::handle_events;

fn run(app: &mut App, terminal: &mut DefaultTerminal) -> io::Result<()>
{
    while !app.exit {
        terminal.draw(|frame| draw(app, frame))?;
        handle_events(app)?;
    }

    Ok(())
}

fn draw(app: &App, frame: &mut Frame) {
    frame.render_widget(app, frame.area());
}

fn main() -> io::Result<()> {
    ratatui::run(|terminal| run(&mut App::default(), terminal))
}
