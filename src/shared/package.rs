use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Packages {
    pub formulae: BTreeMap<String, String>,
    pub casks: BTreeMap<String, String>,
    pub packages: BTreeMap<String, String>,
}

impl Packages {
    pub fn parse(source: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(source)
    }

    pub fn merge(&mut self, other: Self) {
        self.formulae.extend(other.formulae);
        self.casks.extend(other.casks);
        self.packages.extend(other.packages);
    }
}

pub fn get_shared_packages(platform_source: &str) -> Result<Packages, toml::de::Error> {
    let mut packages = Packages::parse(include_str!("../../packages/shared/packages.toml"))?;
    packages.merge(Packages::parse(platform_source)?);

    Ok(packages)
}
