use std::collections::BTreeMap;
use std::io::{Error, Result};
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::tool::Tool;

/// What the repository on GitHub should be set to, which this only compares: a person changes it there.
pub struct Github {
    /// By the address under `repos/<repository>` that says it, the least that its answer has to hold.
    wanted: BTreeMap<String, Value>,
}

impl Github {
    const FILE: &str = ".github/settings.toml";
    /// What the repository says of itself, which has no address below it.
    const ITSELF: &str = "repository";

    pub fn read(root: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(root.join(Self::FILE))?;
        Ok(Self { wanted: toml::from_str(&text).map_err(Error::other)? })
    }

    /// Every setting that is not as it should be, one to a line. It asks as whoever is signed in to `gh`, and only reads.
    pub fn differences(&self) -> Result<Vec<String>> {
        // `gh` puts in the repository this folder is a copy of.
        let mut found = Vec::new();
        for (address, wanted) in &self.wanted {
            let below = if address == Self::ITSELF { String::new() } else { format!("/{address}") };
            // An address that is not there is how GitHub says that some settings are off, so the others are still asked for.
            match Tool(Command::new("gh").args(["api", &format!("repos/{{owner}}/{{repo}}{below}")])).said() {
                Ok(said) => Self::compare(address, wanted, &serde_json::from_slice(&said)?, &mut found),
                Err(error) => found.push(format!("{address}: {error}")),
            }
        }
        Ok(found)
    }

    /// Whether all that is wanted is there. More may be: GitHub says much that nobody here set.
    fn holds(wanted: &Value, there: &Value) -> bool {
        let mut found = Vec::new();
        Self::compare("", wanted, there, &mut found);
        found.is_empty()
    }

    fn compare(at: &str, wanted: &Value, there: &Value, found: &mut Vec<String>) {
        match (wanted, there) {
            (Value::Object(wanted), Value::Object(there)) => {
                for (key, wanted) in wanted {
                    Self::compare(&format!("{at}.{key}"), wanted, there.get(key).unwrap_or(&Value::Null), found);
                }
            }
            (Value::Array(wanted), Value::Array(there)) => {
                let lost = wanted.iter().filter(|wanted| !there.iter().any(|there| Self::holds(wanted, there)));
                found.extend(lost.map(|lost| format!("{at}: {lost} is missing")));
            }
            _ if wanted == there => {}
            _ => found.push(format!("{at}: is {there}, should be {wanted}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::json;

    use super::Github;
    use crate::rule::Needed;

    #[test]
    fn only_what_is_wanted_is_compared() {
        let wanted = json!({"wiki": false, "scan": {"status": "on"}, "topics": ["ssh"], "rules": [{"type": "a", "of": {"n": 1}}]});
        let there = json!({"wiki": true, "scan": {"status": "on", "more": 1}, "id": 7, "topics": ["blog"], "rules": [{"type": "a", "of": {"n": 1, "m": 2}}]});
        let mut found = Vec::new();
        Github::compare("repository", &wanted, &there, &mut found);
        assert_eq!(found, ["repository.topics: \"ssh\" is missing", "repository.wiki: is true, should be false"]);
    }

    #[test]
    fn what_is_not_said_is_a_difference() {
        assert!(!Github::holds(&json!({"enabled": true}), &json!({})));
        assert!(!Github::holds(&json!([{"type": "deletion"}]), &json!([])));
    }

    /// The check that `main` asks for is the job that waits for all others.
    #[test]
    fn the_settings_ask_for_the_job_that_waits() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
        let wanted = Github::read(root).unwrap().wanted;
        let checks = json!([{"parameters": {"required_status_checks": [{"context": Needed::JOB}]}}]);
        assert!(Github::holds(&checks, &wanted["rules/branches/main"]));
    }
}
