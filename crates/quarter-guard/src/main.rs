// SPDX-License-Identifier: Apache-2.0
//! Quarter Guard, `quarter guard check`: read Python, JavaScript and TypeScript source on your
//! own machine, find the money-integration mistakes C0 to C7 with static rules (no model, no
//! network), and report each with its fix and a source.
mod config;
mod finding;
mod lang;
mod names;
mod report;
mod suppress;
mod walk;

use std::collections::HashMap;
use std::collections::HashSet;
use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use config::Config;
use finding::{Finding, Rule};
use report::Format;

#[derive(Parser)]
#[command(
    name = "quarter-guard",
    version,
    about = "Check money code for integration mistakes."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check the given files and folders.
    Check(CheckArgs),
}

#[derive(clap::Args)]
struct CheckArgs {
    /// Files or folders to check.
    paths: Vec<String>,
    /// Output format.
    #[arg(long, value_enum, default_value_t = FormatArg::Text)]
    format: FormatArg,
    /// Limit the check to these rule ids, comma-separated (for example C1,C2).
    #[arg(long)]
    rules: Option<String>,
    /// Path to a guard.toml; otherwise guard.toml in the current folder is used if present.
    #[arg(long)]
    config: Option<String>,
}

#[derive(Clone, Copy, ValueEnum)]
enum FormatArg {
    Text,
    Json,
    Sarif,
}

impl From<FormatArg> for Format {
    fn from(f: FormatArg) -> Self {
        match f {
            FormatArg::Text => Format::Text,
            FormatArg::Json => Format::Json,
            FormatArg::Sarif => Format::Sarif,
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let Command::Check(args) = cli.command;
    match run(&args) {
        Ok(found) => {
            if found {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(msg) => {
            eprintln!("quarter-guard: {msg}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &CheckArgs) -> Result<bool, String> {
    let config = match &args.config {
        Some(p) => Config::load(Path::new(p))?,
        None if Path::new("guard.toml").exists() => Config::load(Path::new("guard.toml"))?,
        None => Config::default(),
    };

    let only: Option<HashSet<Rule>> = match &args.rules {
        Some(list) => {
            let mut set = HashSet::new();
            for id in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                let rule = Rule::parse(id).ok_or_else(|| format!("unknown rule: {id}"))?;
                set.insert(rule);
            }
            Some(set)
        }
        None => None,
    };

    let mut targets = Vec::new();
    for path in &args.paths {
        walk::collect(path, &mut targets)?;
    }
    targets.retain(|t| included(&config, &t.display));

    let extra = config.amount_names.clone();
    let mut findings = Vec::new();
    let mut noted = false;
    for t in &targets {
        let Ok(bytes) = std::fs::read(&t.abs) else {
            continue;
        };
        // A file we cannot decode is noted on stderr, not silently dropped. This is not a misuse
        // of the tool, so it raises the "something to look at" exit 1, not exit 2.
        let Ok(text) = String::from_utf8(bytes) else {
            eprintln!("quarter-guard: not scanned: not UTF-8 {}", t.display);
            noted = true;
            continue;
        };
        let src = finding::Source::new(text);
        findings.extend(lang::detect(t.lang, &src, &t.display, &extra));
    }

    findings.retain(|f| !config.disable.contains(&f.rule));
    if let Some(only) = &only {
        findings.retain(|f| only.contains(&f.rule));
    }

    let findings = dedupe(findings);
    let had = !findings.is_empty() || noted;
    print!("{}", report::render(args.format.into(), &findings));
    Ok(had)
}

/// Keep a file if it is not excluded and (when include globs are set) matches one.
fn included(config: &Config, display: &str) -> bool {
    if config.exclude.iter().any(|g| walk::glob_match(g, display)) {
        return false;
    }
    config.include.is_empty() || config.include.iter().any(|g| walk::glob_match(g, display))
}

/// At one position, C3 wins over C1 and C2 (and more generally the higher-numbered rule wins).
/// Then sort by path, line, column, rule.
fn dedupe(findings: Vec<Finding>) -> Vec<Finding> {
    let mut best: HashMap<(String, usize, usize), Finding> = HashMap::new();
    for f in findings {
        let key = (f.path.clone(), f.line, f.column);
        match best.get(&key) {
            Some(existing) if existing.rule >= f.rule => {}
            _ => {
                best.insert(key, f);
            }
        }
    }
    let mut out: Vec<Finding> = best.into_values().collect();
    out.sort_by(|a, b| {
        a.path
            .cmp(&b.path)
            .then(a.line.cmp(&b.line))
            .then(a.column.cmp(&b.column))
            .then(a.rule.cmp(&b.rule))
    });
    out
}
