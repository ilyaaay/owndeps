use crate::{
    darwin::{
        error::Error,
        package::{self, Kind},
    },
    platform::SupportedPlatform,
    shared::package::{Packages, load},
    statistic::UpdateStatistic,
};
use std::{
    collections::{BTreeMap, HashSet},
    io::{self, IsTerminal, Write},
};

pub fn install(dry_run: bool) -> Result<UpdateStatistic, Error> {
    let packages = load(SupportedPlatform::Darwin)?;
    let mut statistic = UpdateStatistic::default();
    let mut has_missing = false;

    for (kind, wanted) in groups(&packages) {
        let installed: HashSet<String> = package::installed(kind)?.into_iter().collect();
        let missing: Vec<String> = wanted
            .keys()
            .filter(|name| !installed.contains(*name))
            .cloned()
            .collect();

        if missing.is_empty() {
            continue;
        }

        has_missing = true;

        if dry_run {
            print_action("install", kind, &missing);
            continue;
        }

        package::install(kind, &missing)?;
        statistic.record_success(missing.len() as u32);
    }

    if !has_missing {
        println!("all packages already installed");
    } else if !dry_run {
        println!("installed: {}/{}", statistic.success(), statistic.total());
    }

    Ok(statistic)
}

pub fn update(dry_run: bool, assume_yes: bool) -> Result<UpdateStatistic, Error> {
    let packages = load(SupportedPlatform::Darwin)?;
    let mut targets: Vec<(Kind, Vec<String>)> = Vec::new();

    for (kind, wanted) in groups(&packages) {
        let outdated: HashSet<String> = package::outdated(kind)?.into_iter().collect();
        let names: Vec<String> = wanted
            .keys()
            .filter(|name| outdated.contains(*name))
            .cloned()
            .collect();

        if !names.is_empty() {
            targets.push((kind, names));
        }
    }

    if targets.is_empty() {
        println!("all packages up to date");
        return Ok(UpdateStatistic::default());
    }

    println!("available updates:");
    for (kind, names) in &targets {
        for name in names {
            println!("  {name} ({})", kind.label());
        }
    }

    if dry_run {
        for (kind, names) in &targets {
            print_action("upgrade", *kind, names);
        }
        return Ok(UpdateStatistic::default());
    }

    if !assume_yes && !confirm() {
        return Ok(UpdateStatistic::default());
    }

    let mut statistic = UpdateStatistic::default();

    for (kind, names) in &targets {
        package::upgrade(*kind, names)?;
        statistic.record_success(names.len() as u32);
    }

    println!("updated: {}/{}", statistic.success(), statistic.total());

    Ok(statistic)
}

fn groups(packages: &Packages) -> [(Kind, &BTreeMap<String, String>); 2] {
    [
        (Kind::Formula, &packages.formulae),
        (Kind::Cask, &packages.casks),
    ]
}

fn print_action(action: &str, kind: Kind, packages: &[String]) {
    println!(
        "would run: brew {action} {} {}",
        kind.flag(),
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
