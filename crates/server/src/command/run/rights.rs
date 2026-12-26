use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

use super::Run;

/// What the system lets the server do, and what it lets others.
impl Run {
    /// Lets the server have as many files and connections open as the system allows it: the usual start is 1024.
    pub(super) fn files() {
        let limit = getrlimit(Resource::Nofile);
        if let Err(error) = setrlimit(Resource::Nofile, Rlimit { current: limit.maximum, ..limit }) {
            tracing::warn!(%error, "only {:?} files may be open", limit.current);
        }
    }

    /// Keeps the right to a low port, which a service manager may have given, from the programs this starts.
    #[cfg(target_os = "linux")]
    pub(super) fn own() {
        if let Err(error) = rustix::thread::clear_ambient_capability_set() {
            tracing::warn!(%error, "builds keep the rights of the server");
        }
    }

    #[cfg(not(target_os = "linux"))]
    pub(super) fn own() {}
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_container_of_the_server_can_gain_no_right() {
        let compose = include_str!("../../../../../deploy/compose.yaml");
        let ink = compose.split("\n  ink:\n").nth(1).and_then(|rest| rest.split("\n  caddy:\n").next()).unwrap();
        for line in ["security_opt:\n      - no-new-privileges:true\n", "cap_drop:\n      - ALL\n"] {
            assert!(ink.contains(line), "{line}");
        }
    }
}
