use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Position, Rect},
    style::{Color, Stylize},
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph, Widget}
};


use crate::core::app::IvyTUI;

impl Widget for &IvyTUI
{
    fn render(self, area: Rect, buf: &mut Buffer)
    {
        let [header_area, body_area, footer_area] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);

        // BODY AREA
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

        render_header(header_area, buf);
        render_sidebar(sidebar_area, buf);
        render_history(history_area, buf);
        render_input(input_area, buf);

        // FOOTER
        let foother_help = Line::from(vec![
            "[ESC] ".blue().bold(),
            "Exit".into()
        ]);
        Paragraph::new(foother_help).render(footer_area, buf);
    }
}

fn render_header(area: Rect, buf: &mut Buffer)
{
    let block2 = Block::bordered()
        .title(" IvyTUI ".bold())
        .border_set(border::ROUNDED);

    Paragraph::new(" ")
        .block(block2)
        .render(area, buf);
}

fn render_sidebar(area: Rect, buf: &mut Buffer)
{
    let block = Block::bordered()
        .title(" Sessions ".bold())
        .border_set(border::ROUNDED);

    Paragraph::new(" ")
        .block(block)
        .render(area, buf);
}

fn render_history(area: Rect, buf: &mut Buffer)
{
    let block = Block::bordered()
        .title(" Chat ".bold())
        .border_set(border::ROUNDED);

    Paragraph::new(" ")
        .block(block)
        .render(area, buf);
}

fn render_input(area: Rect, buf: &mut Buffer)
{
    let block = Block::bordered()
        .title(" Prompt ".bold())
        .border_set(border::ROUNDED);

    Paragraph::new(" ")
        .block(block)
        .render(area, buf);
}