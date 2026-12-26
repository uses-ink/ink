//! The one line ink reads of a repository's own git config, which a folder from someone else brought along.

use std::io::Read as _;
use std::process::{Command, Stdio};

use camino::{Utf8Path, Utf8PathBuf};
use model::Gate;

/// The remote of a repository that is believed: any other was put there for something else.
const REMOTE: &str = "remote.ink.url";

/// The server the remote leads to. Only of a folder that is a repository itself: one inside it would be sent to where
/// the whole belongs. No git and no such remote both mean that nothing is known here.
pub(super) fn gate(folder: &Utf8Path) -> Option<Gate> {
    let config = config(folder)?;
    let mut git = Command::new("git");
    // That file and what is in it, never what it includes; and from no repository, whose config git would read too.
    git.args(["config", "--no-includes", "--null", "--file"]).arg(config).args(["--get", REMOTE]).current_dir("/");
    let url = git.stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    let url = String::from_utf8(url.stdout).ok()?;
    Gate::of_remote(url.strip_suffix('\0')?)
}

/// The repository's config, when it is a file of a size one writes by hand: a pipe or a device would be read without
/// end, a link may lead anywhere and git takes a value of any size into memory. A working tree of another repository
/// names that one in files of one line.
fn config(folder: &Utf8Path) -> Option<Utf8PathBuf> {
    const MOST: u64 = 1 << 20;
    let dot = folder.join(".git");
    let own = if dot.is_dir() { dot } else { folder.join(line(&dot)?.strip_prefix("gitdir: ")?) };
    let whole = line(&own.join("commondir")).map_or_else(|| own.clone(), |main| own.join(main));
    // Absolute, for git is started elsewhere.
    let config = std::path::absolute(whole.join("config")).ok()?;
    let as_it_is = config.symlink_metadata().ok()?;
    let read = as_it_is.is_file() && as_it_is.len() <= MOST;
    Utf8PathBuf::from_path_buf(config).ok().filter(|_| read)
}

/// What a file of git that holds one path says.
fn line(file: &Utf8Path) -> Option<String> {
    /// More than the longest path a system takes.
    const MOST: u64 = 1 << 13;
    if !file.is_file() {
        return None;
    }
    let mut text = String::new();
    std::fs::File::open(file).ok()?.take(MOST).read_to_string(&mut text).ok()?;
    Some(text.trim_end().to_owned())
}
