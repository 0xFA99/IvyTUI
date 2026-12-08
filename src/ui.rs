use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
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

        render_header(header_area, buf);
        render_sidebar(sidebar_area, buf);
        render_history(self, history_area, buf);
        render_input(input_area, buf);
        render_footer(footer_area, buf);
    }
}

fn render_header(area: Rect, buf: &mut Buffer)
{
    let block = Block::bordered()
        .title(" IvyTUI ".bold())
        .border_set(border::ROUNDED);

    Paragraph::new("Model: qwen2.5 | Homeserver: Ready")
        .block(block)
        .render(area, buf);
}

fn render_sidebar(area: Rect, buf: &mut Buffer)
{
    let block = Block::bordered()
        .title(" Sessions ")
        .border_set(border::ROUNDED);

    Paragraph::new("> Belajar Rust\n  Debug Docket")
        .block(block)
        .render(area, buf);
}

fn render_history(app: &App, area: Rect, buf: &mut Buffer)
{
    let block = Block::bordered()
        .title(" Chat ")
        .border_set(border::ROUNDED);

    let text = format!("Counter / Placeholder chat: {}", app.counter);
    Paragraph::new(text)
        .block(block)
        .render(area, buf);
}

fn render_input(area: Rect, buf: &mut Buffer)
{
    let block = Block::bordered()
        .title(" Prompt ")
        .border_style(Color::Cyan)
        .border_set(border::ROUNDED);

    Paragraph::new("> Ketik pesan di sini...")
        .block(block)
        .render(area, buf);
}

fn render_footer(area: Rect, buf: &mut Buffer)
{
    let help = Line::from(vec![
        " [Tab] ".blue().bold(),
        "Pindah Panel  ".into(),
        "[q] ".blue().bold(),
        "Keluar".into()
    ]);
    Paragraph::new(help).render(area, buf);
}
