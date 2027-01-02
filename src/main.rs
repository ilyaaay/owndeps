mod cli;
mod darwin;
mod error;
mod linux;
mod package;
mod platform;
mod shared;
mod statistic;

use crate::{
    cli::{CommandVariants, Options},
    error::AppError,
    platform::SupportedPlatform,
};
use cli::CliArgs;

fn main() -> Result<(), AppError> {
    let platform = SupportedPlatform::try_new()?;
    let options = CliArgs::new().options();
    let dry_run = options.contains(&Options::DryRun);
    let assume_yes = options.contains(&Options::Yes);

    for x in options {
        match x {
            Options::DryRun | Options::Yes => {}
            Options::Command(command_variants) => match command_variants {
                CommandVariants::Update => match platform {
                    SupportedPlatform::Linux => {
                        linux::update::update(dry_run, assume_yes)?;
                    }
                    SupportedPlatform::Darwin => {
                        darwin::update::update(dry_run, assume_yes)?;
                    }
                },
                CommandVariants::Install => match platform {
                    SupportedPlatform::Linux => {
                        linux::update::install(dry_run)?;
                    }
                    SupportedPlatform::Darwin => {
                        darwin::update::install(dry_run)?;
                    }
                },
            },
            Options::Unknown(x) => eprintln!("unknown option: {x}"),
        }
    }

    Ok(())
}
