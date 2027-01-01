use std::ffi::OsString;
use std::process::ExitCode;

use clap::Parser;
use smart_doc_cli::cli::{Cli, Command};
use smart_doc_cli::commands;
use smart_doc_core::config::{Config, FrameworkKind};
use smart_doc_core::{Error, Result};

fn main() -> ExitCode {
    let mut args: Vec<OsString> = std::env::args_os().collect();
    // When invoked as `cargo smart-doc ...`, cargo prepends the subcommand name "smart-doc"
    if args.get(1).is_some_and(|arg| arg == "smart-doc") {
        args.remove(1);
    }
    let cli = Cli::parse_from(args);
    match run(cli) {
        Ok(true) => ExitCode::SUCCESS,
        // check / diff failed: non-zero exit code for CI gating
        Ok(false) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Run the subcommand; `Ok(false)` means a check failed (non-zero exit code)
fn run(cli: Cli) -> Result<bool> {
    match cli.command {
        Command::Init(args) => {
            commands::init(&cli.config, args.force)?;
            Ok(true)
        }
        Command::Generate(args) => {
            let mut config = Config::load(&cli.config)?;
            if let Some(dir) = args.output_dir {
                config.output.directory = dir;
            }
            if !args.formats.is_empty() {
                config.output.formats = args.formats;
            }
            if let Some(framework) = args.framework {
                let parsed: FrameworkKind = framework.parse().map_err(Error::Config)?;
                config.framework.name = parsed;
            }
            commands::generate(&config)?;
            Ok(true)
        }
        Command::Serve(args) => {
            let config = Config::load(&cli.config)?;
            commands::serve(&config, &args.host, args.port)?;
            Ok(true)
        }
        Command::Watch(args) => {
            let config = Config::load(&cli.config)?;
            commands::watch(&config, args.interval)?;
            Ok(true)
        }
        Command::Check => {
            let config = Config::load(&cli.config)?;
            commands::check(&config)
        }
        Command::Diff(args) => {
            let config = Config::load(&cli.config)?;
            commands::diff(&config, args.baseline.as_deref())
        }
    }
}
