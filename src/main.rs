fn main() -> std::io::Result<()>
{
    // let mut app= App::default();
    // let mut terminal = ratatui::init();
    // let result = ivy::run(&mut app, &mut terminal);
    // ratatui::restore();
    // result

    ivy::run()?;

    Ok(())
}