use crate::platform::SupportedPlatform;
use serde::Deserialize;
use std::collections::BTreeMap;

const SHARED: &str = include_str!("../../packages/shared/packages.toml");
const DARWIN: &str = include_str!("../../packages/darwin/packages.toml");
const LINUX: &str = include_str!("../../packages/linux/packages.toml");

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Packages {
    pub formulae: BTreeMap<String, String>,
    pub casks: BTreeMap<String, String>,
}

impl Packages {
    pub fn parse(source: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(source)
    }

    pub fn merge(&mut self, other: Self) {
        self.formulae.extend(other.formulae);
        self.casks.extend(other.casks);
    }
}

pub fn load(platform: SupportedPlatform) -> Result<Packages, toml::de::Error> {
    let mut packages = Packages::parse(SHARED)?;

    let platform_packages = match platform {
        SupportedPlatform::Darwin => DARWIN,
        SupportedPlatform::Linux => LINUX,
    };
    packages.merge(Packages::parse(platform_packages)?);

    Ok(packages)
}
