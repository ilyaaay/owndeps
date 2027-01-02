use crate::{
    darwin::error::Error,
    shared::package::{Packages, get_shared_packages},
};
use std::process::Command;

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Formula,
    Cask,
}

impl Kind {
    pub fn flag(self) -> &'static str {
        match self {
            Self::Formula => "--formula",
            Self::Cask => "--cask",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Formula => "formula",
            Self::Cask => "cask",
        }
    }
}

pub fn get_packages() -> Result<Packages, Error> {
    Ok(get_shared_packages(include_str!(
        "../../packages/darwin/packages.toml"
    ))?)
}

pub fn installed(kind: Kind) -> Result<Vec<String>, Error> {
    let output = run_capture(&["list", kind.flag()])?;

    Ok(parse_names(&output))
}

pub fn outdated(kind: Kind) -> Result<Vec<String>, Error> {
    let output = run_capture(&["outdated", kind.flag()])?;

    Ok(parse_names(&output))
}

pub fn install(kind: Kind, packages: &[String]) -> Result<(), Error> {
    let mut args = vec!["install", kind.flag()];
    args.extend(packages.iter().map(String::as_str));

    run(&args)
}

pub fn upgrade(kind: Kind, packages: &[String]) -> Result<(), Error> {
    let mut args = vec!["upgrade", kind.flag()];
    args.extend(packages.iter().map(String::as_str));

    run(&args)
}

fn run(args: &[&str]) -> Result<(), Error> {
    let status = Command::new("brew").args(args).status()?;

    if !status.success() {
        return Err(Error::CommandFailed {
            command: format_command(args),
            status,
            stderr: String::new(),
        });
    }

    Ok(())
}

fn run_capture(args: &[&str]) -> Result<String, Error> {
    let output = Command::new("brew").args(args).output()?;

    if !output.status.success() {
        return Err(Error::CommandFailed {
            command: format_command(args),
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim().into(),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn parse_names(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

fn format_command(args: &[&str]) -> String {
    format!("brew {}", args.join(" "))
}
