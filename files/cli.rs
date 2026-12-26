//! Minimal command-line interface for the Powerarchiver 2025 Toolbox helper binary.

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
    "Powerarchiver 2025 Toolbox v4.9.12 - Windows helper\n\
     \n\
     USAGE:\n\
         powerarchiver-2025-toolbox-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Powerarchiver 2025 Toolbox\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Powerarchiver 2025 Toolbox and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
