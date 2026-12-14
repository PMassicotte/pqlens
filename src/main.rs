mod app;
mod filter;
mod geo;
mod keymaps;
mod reader;
mod sorter;
mod ui;

use std::path::PathBuf;

use crate::app::App;
use crate::ui::render;

use clap::Parser;
use color_eyre::eyre::Ok;
use crossterm::event;

#[derive(Parser)]
#[command(version, long_about = None)]
struct Cli {
    /// Input file
    filename: PathBuf,

    /// Show schema only
    #[arg(short, long)]
    schema: bool,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let cli = Cli::parse();

    let mut app = App::new(&cli.filename)?;

    if cli.schema {
        println!("{}", app.preview.schema());
        return Ok(());
    }

    ratatui::run(|terminal| {
        while !app.should_quit {
            terminal.draw(|frame| {
                render(frame, &mut app);
            })?;

            if let Some(key) = event::read()?.as_key_press_event() {
                app.handle_key(key)?;
            }
        }

        Ok(())
    })
}
