use crate::linux::disribution::DistributionError;
use std::io;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Distribution(DistributionError),
    Update,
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
