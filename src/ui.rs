use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Position, Rect},
    style::{Color, Stylize},
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph, Widget}
};

use crate::app::App;

impl Widget for &App
{
    fn render(self, area: Rect, buf: &mut Buffer)
    {
        let [header_area, body_area, footer_area] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1)
        ])
        .areas(area);

        let [sidebar_area, chat_area] = Layout::horizontal([
            Constraint::Length(24),
            Constraint::Min(0)
        ])
        .areas(body_area);

        let [history_area, input_area] = Layout::vertical([
            Constraint::Min(0),
            Constraint::Length(3)
        ])
        .areas(chat_area);

        render_header(header_area, buf, self.mouse_pos);
        render_sidebar(sidebar_area, buf, self.mouse_pos);
        render_history(self, history_area, buf);
        render_input(self, input_area, buf);
        render_footer(footer_area, buf);
    }
}

fn render_header(area: Rect, buf: &mut Buffer, mouse_pos: Option<Position>)
{
    let block = hover_block(" IvyUI ".bold(), area, mouse_pos, None);

    Paragraph::new(" ")
        .block(block)
        .render(area, buf);
}

fn render_sidebar(area: Rect, buf: &mut Buffer, mouse_pos: Option<Position>)
{
    let block = hover_block(" Sessions ", area, mouse_pos, None);

    Paragraph::new(" ")
        .block(block)
        .render(area, buf);
}

fn render_history(app: &App, area: Rect, buf: &mut Buffer)
{
    let block = hover_block(" Chat ", area, app.mouse_pos, None);
    Paragraph::new(" ")
        .block(block)
        .render(area, buf);
}

fn render_input(app: &App, area: Rect, buf: &mut Buffer)
{
    let block = hover_block(" Prompt ", area, app.mouse_pos, Some(Color::Cyan));
    let text = if app.input.is_empty() {
        "> ".to_string()
    } else {
        format!("> {}_", app.input)
    };

    Paragraph::new(text)
        .block(block)
        .render(area, buf);
}

fn render_footer(area: Rect, buf: &mut Buffer)
{
    let help = Line::from(vec![
        "[Esc] ".blue().bold(),
        "Keluar".into()
    ]);
    Paragraph::new(help).render(area, buf);
}

fn hover_block<'a> (
    title: impl Into<Line<'a>>,
    area: Rect,
    mouse_pos: Option<Position>,
    default_color: Option<Color>
) -> Block<'a>
{
    let is_hovered = mouse_pos.is_some_and(|pos| area.contains(pos));

    let mut block = Block::bordered()
        .title(title)
        .border_set(border::ROUNDED);

    if is_hovered {
        block = block.border_style(Color::Blue);
    } else if let Some(color) = default_color {
        block = block.border_style(color);
    }

    block
}
