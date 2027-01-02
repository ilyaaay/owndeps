use crate::{darwin, linux, platform::PlatformError};
use std::io;

#[derive(Debug)]
pub enum AppError {
    Platform(PlatformError),
    Io(io::Error),
    UpdateLinux(linux::error::Error),
    UpdateDarwin(darwin::error::Error),
}

impl From<PlatformError> for AppError {
    fn from(value: PlatformError) -> Self {
        Self::Platform(value)
    }
}

impl From<io::Error> for AppError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<linux::error::Error> for AppError {
    fn from(value: linux::error::Error) -> Self {
        Self::UpdateLinux(value)
    }
}

impl From<darwin::error::Error> for AppError {
    fn from(value: darwin::error::Error) -> Self {
        Self::UpdateDarwin(value)
    }
}
