//! `guard.toml`: extra amount names, include and exclude globs, and rules to turn off.
//! Any other key is refused, naming it.
use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;

use crate::finding::Rule;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Raw {
    #[serde(default)]
    amount_names: Vec<String>,
    #[serde(default)]
    include: Vec<String>,
    #[serde(default)]
    exclude: Vec<String>,
    #[serde(default)]
    disable: Vec<String>,
}

#[derive(Default)]
pub struct Config {
    pub amount_names: HashSet<String>,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub disable: HashSet<Rule>,
}

impl Config {
    /// Parse the text of a `guard.toml`. An unknown key or an unknown rule id is an error.
    pub fn parse(text: &str) -> Result<Config, String> {
        let raw: Raw = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut disable = HashSet::new();
        for id in &raw.disable {
            match Rule::parse(id) {
                Some(r) => {
                    disable.insert(r);
                }
                None => return Err(format!("unknown rule id in disable: {id}")),
            }
        }
        Ok(Config {
            amount_names: raw.amount_names.into_iter().collect(),
            include: raw.include,
            exclude: raw.exclude,
            disable,
        })
    }

    pub fn load(path: &Path) -> Result<Config, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read config {}: {e}", path.display()))?;
        Config::parse(&text)
    }
}
