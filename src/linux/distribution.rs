use std::{
    fs::File,
    io::{self, ErrorKind, Read},
};

#[derive(Debug)]
pub enum DistributionError {
    Unsupported(String),
}

#[derive(Debug, Clone, Copy)]
pub enum SupportedDistributions {
    Fedora,
}

impl SupportedDistributions {
    pub fn package_manager(&self) -> &str {
        match self {
            SupportedDistributions::Fedora => "dnf",
        }
    }

    pub fn packages_source(&self) -> &'static str {
        match self {
            SupportedDistributions::Fedora => include_str!("../../packages/linux/fedora.toml"),
        }
    }
}

impl std::fmt::Display for SupportedDistributions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "fedora")
    }
}

impl TryFrom<&str> for SupportedDistributions {
    type Error = DistributionError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "fedora" => Ok(SupportedDistributions::Fedora),
            x => Err(DistributionError::Unsupported(x.into())),
        }
    }
}

pub fn read_os_file() -> io::Result<String> {
    let mut file = match File::open("/etc/os-release") {
        Ok(x) => Ok(x),
        Err(x) if x.kind() == io::ErrorKind::NotFound => File::open("/usr/lib/os-release"),
        Err(x) => Err(x),
    }?;

    let mut buffer = String::new();
    file.read_to_string(&mut buffer)?;

    Ok(buffer)
}

pub fn get_distribution<'a, I: Iterator<Item = &'a str>>(iterator: I) -> io::Result<String> {
    for line in iterator {
        if let Some((key, value)) = line.split_once('=')
            && key == "ID"
        {
            return Ok(value.trim().trim_matches('"').into());
        }
    }

    Err(io::Error::new(
        ErrorKind::NotFound,
        "Can't find linux distribution",
    ))
}
