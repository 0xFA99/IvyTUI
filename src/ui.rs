use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use crate::core::app::IvyTUI as App;

use ratatui::widgets::Widget;

impl Widget for &App
{
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
    }
}