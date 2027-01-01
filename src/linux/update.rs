use crate::{
    linux::{
        disribution::{SupportedDistributions, get_distribution, read_os_file},
        error::Error,
    },
    statistic::UpdateStatistic,
};
use std::process::Command;

pub fn update() -> Result<UpdateStatistic, Error> {
    let x = read_os_file()?;
    let supported_distribution: SupportedDistributions =
        get_distribution(x.lines())?.as_str().try_into()?;

    let (mut success, mut failed) = (0, 0);

    match supported_distribution {
        SupportedDistributions::Fedora => {
            let output = Command::new("sudo")
                .arg(supported_distribution.package_manager())
                .arg("install")
                .output()?;
        }
    }

    Ok(UpdateStatistic::default())
}
