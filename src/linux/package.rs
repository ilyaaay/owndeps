use crate::{
    linux::{distribution::SupportedDistributions, error::Error},
    shared::package::{Packages, get_shared_packages},
};
use std::{
    collections::HashSet,
    process::Command,
};

pub fn get_packages(distribution: SupportedDistributions) -> Result<Packages, Error> {
    Ok(get_shared_packages(distribution.packages_source())?)
}

pub fn installed() -> Result<HashSet<String>, Error> {
    let output = run_capture("rpm", &["-qa", "--qf", "%{NAME}\\n"])?;

    Ok(parse_names(&output))
}

pub fn outdated(distribution: SupportedDistributions) -> Result<HashSet<String>, Error> {
    let manager = distribution.package_manager();
    let args = ["-q", "check-update"];
    let output = Command::new(manager).args(args).output()?;

    if output.status.success() {
        return Ok(HashSet::new());
    }

    if output.status.code() == Some(100) {
        let stdout = String::from_utf8_lossy(&output.stdout);

        return Ok(parse_update_names(&stdout));
    }

    Err(Error::CommandFailed {
        command: format_command(manager, &args),
        status: output.status,
        stderr: String::from_utf8_lossy(&output.stderr).trim().into(),
    })
}

pub fn install(distribution: SupportedDistributions, packages: &[String]) -> Result<(), Error> {
    run_sudo(distribution.package_manager(), "install", packages)
}

pub fn upgrade(distribution: SupportedDistributions, packages: &[String]) -> Result<(), Error> {
    run_sudo(distribution.package_manager(), "upgrade", packages)
}

fn run_sudo(manager: &str, action: &str, packages: &[String]) -> Result<(), Error> {
    let mut args = vec![manager, action, "-y"];
    args.extend(packages.iter().map(String::as_str));

    let status = Command::new("sudo").args(&args).status()?;

    if !status.success() {
        return Err(Error::CommandFailed {
            command: format_command("sudo", &args),
            status,
            stderr: String::new(),
        });
    }

    Ok(())
}

fn run_capture(program: &str, args: &[&str]) -> Result<String, Error> {
    let output = Command::new(program).args(args).output()?;

    if !output.status.success() {
        return Err(Error::CommandFailed {
            command: format_command(program, args),
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim().into(),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn parse_names(output: &str) -> HashSet<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

fn parse_update_names(output: &str) -> HashSet<String> {
    output
        .lines()
        .filter(|line| !line.starts_with(char::is_whitespace))
        .filter_map(|line| {
            let mut tokens = line.split_whitespace();
            let name = tokens.next()?;
            let second = tokens.next()?;

            if let Some((name, _)) = name.rsplit_once('.') {
                return Some(name.to_owned());
            }

            is_arch(second).then(|| name.to_owned())
        })
        .collect()
}

fn is_arch(value: &str) -> bool {
    matches!(
        value,
        "x86_64" | "aarch64" | "noarch" | "i686" | "armv7hl" | "ppc64le" | "s390x" | "riscv64"
    )
}

fn format_command(program: &str, args: &[&str]) -> String {
    format!("{program} {}", args.join(" "))
}
