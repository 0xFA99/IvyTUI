mod core;

use ratatui::Frame;
use core::app::IvyTUI as App;

fn draw(app: &App, frame: &mut Frame)
{
    frame.render_widget(app, frame.area());
}

pub fn run() -> std::io::Result<()>
{
    let mut app = App::default();
    let mut terminal = ratatui::init();

    while !app.exit
    {
        terminal.draw(|frame| draw(&app, frame))?;
        core::event::handle_events(&mut app)?;
    }

    ratatui::restore();
    Ok(())
}