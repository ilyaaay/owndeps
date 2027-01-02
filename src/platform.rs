#[derive(Debug, Clone, Copy)]
pub enum SupportedPlatform {
    Linux,
    Darwin,
}

impl TryFrom<&str> for SupportedPlatform {
    type Error = PlatformError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "macos" => Ok(SupportedPlatform::Darwin),
            "linux" => Ok(SupportedPlatform::Linux),
            x => Err(PlatformError::Unsupported(x.into())),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum PlatformError {
    Unsupported(String),
}

impl std::fmt::Display for PlatformError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlatformError::Unsupported(x) => write!(f, "unsupported platform: {x}"),
        }
    }
}

impl SupportedPlatform {
    pub fn try_new() -> Result<Self, PlatformError> {
        let platform = std::env::consts::OS;

        platform.try_into()
    }
}

#[cfg(test)]
mod platform_tests {
    use crate::platform::{PlatformError, SupportedPlatform};

    #[test]
    fn unsupported_platform() {
        let actual = SupportedPlatform::try_from("windows").unwrap_err();

        assert!(matches!(actual, PlatformError::Unsupported(_)))
    }
}
