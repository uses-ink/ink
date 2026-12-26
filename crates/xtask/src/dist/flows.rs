//! What the workflows of a release have to hold to, which GitHub would show only once it was too late.

use std::path::Path;

use serde_json::Value;

fn workflow(name: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let text = std::fs::read_to_string(root.join(".github/workflows").join(name)).unwrap();
    serde_saphyr::from_str(&text).unwrap()
}

/// All that the steps of a job run.
fn runs(job: &Value) -> String {
    let steps = job["steps"].as_array().into_iter().flatten();
    steps.filter_map(|step| step["run"].as_str()).collect::<Vec<_>>().join("\n")
}

#[test]
fn nothing_is_signed_or_drafted_before_the_tag_and_the_commit_are_checked() {
    let release = workflow("release.yml");
    let mut asked = 0;
    for (name, job) in release["jobs"].as_object().unwrap() {
        let may = |what: &str| job["permissions"][what] == "write";
        if may("id-token") || may("contents") {
            let needs = job["needs"].as_array().unwrap();
            for before in ["notes", "check"] {
                assert!(needs.iter().any(|need| need == before), "{name} does not wait for {before}");
            }
            // `always()` or the like would run it although what it waits for failed.
            let on = job["if"].as_str();
            assert!(on.is_none_or(|on| on == "github.event_name == 'push'"), "{name} runs on: {on:?}");
            asked += 1;
        }
    }
    assert_eq!(asked, 2, "the one that signs and the one that drafts");
    assert_eq!(release["jobs"]["check"]["uses"], "$/.github/workflows/check.yml");
    assert!(workflow("check.yml")["on"].as_object().unwrap().contains_key("workflow_call"));
}

#[test]
fn a_tag_is_drafted_once_and_each_system_is_heard() {
    let release = workflow("release.yml");
    assert_eq!(release["concurrency"]["group"], "release-${{ github.ref }}");
    let draft = runs(&release["jobs"]["draft"]);
    let stops = |line: &str| line.contains("has a release already") && line.contains("exit 1;");
    assert!(draft.lines().any(stops), "{draft}");
    assert_eq!(release["jobs"]["build"]["strategy"]["fail-fast"], false);
}

#[test]
fn every_tool_of_a_release_is_of_a_said_version() {
    let release = workflow("release.yml");
    let steps = release["jobs"]["build"]["steps"].as_array().unwrap();
    let tools: Vec<_> = steps.iter().filter_map(|step| step["with"]["tool"].as_str()).collect();
    assert_ne!(tools, [""; 0]);
    for tool in tools.iter().flat_map(|tools| tools.split(',')) {
        assert!(tool.contains('@'), "{tool}");
    }
}

#[test]
fn the_image_takes_only_what_this_release_made_and_joins_it_by_digest() {
    let publish = workflow("publish.yml");
    let build = runs(&publish["jobs"]["build"]);
    for flag in ["--source-ref", "--signer-workflow", "--strip-components=1", "--digestfile"] {
        assert!(build.contains(flag), "{flag}");
    }
    let joined = runs(&publish["jobs"]["manifest"]);
    assert!(joined.contains("docker://$IMAGE@"), "{joined}");
    assert!(!joined.contains("$GITHUB_REF_NAME-"), "a tag of one processor is read back: {joined}");
}
