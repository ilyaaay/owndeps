mod cli;
mod darwin;
mod error;
mod linux;
mod package;
mod platform;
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

    if options.contains(&Options::DryRun) {
        println!("dry run finished");

        return Ok(());
    }

    for x in options {
        match x {
            Options::DryRun => todo!(),
            Options::Command(command_variants) => match command_variants {
                CommandVariants::Update => match platform {
                    SupportedPlatform::Linux => {
                        linux::update::update()?;
                    }
                    SupportedPlatform::Darwin => unimplemented!(),
                },
            },
            Options::Unknown(x) => eprintln!("unknown option: {x}"),
        }
    }

    Ok(())
}
