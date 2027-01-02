use crate::linux::distribution::DistributionError;
use std::{io, process::ExitStatus};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Distribution(DistributionError),
    Packages(toml::de::Error),
    CommandFailed {
        command: String,
        status: ExitStatus,
        stderr: String,
    },
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<DistributionError> for Error {
    fn from(value: DistributionError) -> Self {
        Self::Distribution(value)
    }
}

impl From<toml::de::Error> for Error {
    fn from(value: toml::de::Error) -> Self {
        Self::Packages(value)
    }
}
