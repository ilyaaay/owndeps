use crate::{
    linux::{
        distribution::{SupportedDistributions, get_distribution, read_os_file},
        error::Error,
        package,
    },
    statistic::UpdateStatistic,
};
use std::io::{self, IsTerminal, Write};

pub fn install(dry_run: bool) -> Result<UpdateStatistic, Error> {
    let distribution = current_distribution()?;
    let packages = package::get_packages(distribution)?;
    let installed = package::installed()?;
    let missing: Vec<String> = packages
        .packages
        .keys()
        .filter(|name| !installed.contains(*name))
        .cloned()
        .collect();

    if missing.is_empty() {
        println!("all packages already installed");
        return Ok(UpdateStatistic::default());
    }

    if dry_run {
        print_action("install", distribution, &missing);
        return Ok(UpdateStatistic::default());
    }

    package::install(distribution, &missing)?;

    let mut statistic = UpdateStatistic::default();
    statistic.record_success(missing.len() as u32);
    println!("installed: {}/{}", statistic.success(), statistic.total());

    Ok(statistic)
}

pub fn update(dry_run: bool, assume_yes: bool) -> Result<UpdateStatistic, Error> {
    let distribution = current_distribution()?;
    let packages = package::get_packages(distribution)?;
    let outdated = package::outdated(distribution)?;
    let targets: Vec<String> = packages
        .packages
        .keys()
        .filter(|name| outdated.contains(*name))
        .cloned()
        .collect();

    if targets.is_empty() {
        println!("all packages up to date");
        return Ok(UpdateStatistic::default());
    }

    println!("available updates:");
    for name in &targets {
        println!("  {name}");
    }

    if dry_run {
        print_action("upgrade", distribution, &targets);
        return Ok(UpdateStatistic::default());
    }

    if !assume_yes && !confirm() {
        return Ok(UpdateStatistic::default());
    }

    package::upgrade(distribution, &targets)?;

    let mut statistic = UpdateStatistic::default();
    statistic.record_success(targets.len() as u32);
    println!("updated: {}/{}", statistic.success(), statistic.total());

    Ok(statistic)
}

fn current_distribution() -> Result<SupportedDistributions, Error> {
    let os_release = read_os_file()?;
    let id = get_distribution(os_release.lines())?;

    Ok(id.as_str().try_into()?)
}

fn print_action(action: &str, distribution: SupportedDistributions, packages: &[String]) {
    println!(
        "would run: sudo {} {action} -y {}",
        distribution.package_manager(),
        packages.join(" ")
    );
}

fn confirm() -> bool {
    if !io::stdin().is_terminal() {
        println!("update skipped (use --yes)");
        return false;
    }

    print!("update? [y/N] ");

    if io::stdout().flush().is_err() {
        return false;
    }

    let mut answer = String::new();
    if io::stdin().read_line(&mut answer).is_err() {
        return false;
    }

    matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}
