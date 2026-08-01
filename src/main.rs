mod app;
mod buffer;
mod editor;
mod history;
mod mode;
mod notification;
mod syntax;
mod ui;

use std::path::PathBuf;

use clap::Parser;

use app::App;

#[derive(Parser, Debug)]
#[command(name = "bedit", version, about = "BeagleEditor TUI")]
struct Args {
    /// File to open
    file: Option<PathBuf>,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let args = Args::parse();

    let terminal = ratatui::init();

    let result = App::new(args.file).run(terminal);

    ratatui::restore();

    result
}
