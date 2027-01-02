use std::env::{self};

pub struct CliArgs(Vec<String>);

impl CliArgs {
    pub fn new() -> Self {
        CliArgs(env::args().skip(1).collect())
    }

    pub fn options(&mut self) -> Vec<Options> {
        self.0.sort_unstable();
        self.0.dedup();

        self.0.iter().map(|x| x.as_str().into()).collect::<Vec<_>>()
    }
}

#[derive(Debug, PartialEq)]
pub enum Options {
    DryRun,
    Yes,
    Command(CommandVariants),
    Unknown(String),
}

impl From<&str> for Options {
    fn from(value: &str) -> Self {
        match value {
            "--install" | "--i" => Self::Command(CommandVariants::Install),
            "--update" | "--u" => Self::Command(CommandVariants::Update),
            "--dry-run" => Self::DryRun,
            "--yes" | "--y" => Self::Yes,
            x => Options::Unknown(x.into()),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum CommandVariants {
    Install,
    Update,
}
