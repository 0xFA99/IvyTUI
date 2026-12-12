use ratatui::Frame;

#[derive(Debug, Default)]
pub(crate) struct IvyTUI
{
    pub(crate) exit: bool
}

impl IvyTUI
{
    pub(crate) fn exit(&mut self) { self.exit = true; }
}

pub(crate) fn draw(app: &IvyTUI, frame: &mut Frame)
{
    frame.render_widget(app, frame.area());
}

pub fn jalankan() {
    println!("Ini dari file app.rs");

    crate::core::event::tangani();
}
