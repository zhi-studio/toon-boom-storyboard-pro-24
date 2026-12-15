//! Minimal command-line interface for the Toon Boom Storyboard Pro 24 helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Toon Boom Storyboard Pro 24 v2.8.29 - Windows helper\n\
     \n\
     USAGE:\n\
         toon-boom-storyboard-pro-24-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Toon Boom Storyboard Pro 24\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Toon Boom Storyboard Pro 24 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
