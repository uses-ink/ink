use std::collections::BTreeMap;

use serde::Deserialize;

use super::Rule;
use crate::repo::Repo;

/// The one job that `main` asks for waits for every other of its workflow, so that none can fail unseen.
pub struct Needed;

#[derive(Deserialize)]
struct Workflow {
    jobs: BTreeMap<String, Job>,
}

#[derive(Deserialize)]
struct Job {
    #[serde(default)]
    needs: Vec<String>,
}

impl Needed {
    pub const WORKFLOW: &str = ".github/workflows/check.yml";
    pub const JOB: &str = "passed";
}

impl Rule for Needed {
    const NAME: &'static str = "needed";

    fn breaches(repo: &Repo) -> Vec<(String, String)> {
        let says = match serde_saphyr::from_str::<Workflow>(repo.text(Self::WORKFLOW)) {
            Err(error) => vec![error.to_string()],
            Ok(Workflow { jobs }) => match jobs.get(Self::JOB) {
                None => vec![format!("there is no job {}", Self::JOB)],
                Some(last) => {
                    let others = jobs.keys().filter(|job| *job != Self::JOB && !last.needs.contains(job));
                    others.map(|job| format!("{} does not wait for {job}", Self::JOB)).collect()
                }
            },
        };
        says.into_iter().map(|says| (Self::WORKFLOW.to_owned(), says)).collect()
    }
}
