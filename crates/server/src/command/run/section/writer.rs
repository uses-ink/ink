use std::num::NonZeroUsize;
use std::sync::LazyLock;

use clap::Args;
use model::Size;
use site::Limits;

use crate::command::rate::Rate;

/// The sizes of ink's own hosting, as a host types them.
static FILE: LazyLock<String> = LazyLock::new(|| format!("{:#}", Size(Limits::HOSTED.file_bytes)));
static FOLDER: LazyLock<String> = LazyLock::new(|| format!("{:#}", Size(Limits::HOSTED.total_bytes)));
static SITE: LazyLock<String> = LazyLock::new(|| format!("{:#}", Size(Limits::HOSTED.output)));
static SEARCH: LazyLock<String> = LazyLock::new(|| format!("{:#}", Size(Limits::HOSTED.search)));

/// What one writer may have.
#[derive(Debug, Args)]
#[command(next_help_heading = "writer")]
#[group(skip)]
pub struct Writer {
    /// The most files and folders one writer may have.
    #[arg(id = "writer.files", value_name = "COUNT", default_value_t = NonZeroUsize::MIN.saturating_add(Limits::HOSTED.files - 1))]
    pub files: NonZeroUsize,
    /// The most one file may hold.
    #[arg(id = "writer.file", value_name = "SIZE", default_value = FILE.as_str())]
    pub file: Size,
    /// The most one writer's folder may hold.
    #[arg(id = "writer.folder", value_name = "SIZE", default_value = FOLDER.as_str())]
    pub folder: Size,
    /// The most one finished site may hold.
    #[arg(id = "writer.site", value_name = "SIZE", default_value = SITE.as_str())]
    pub site: Size,
    /// The most text of one site that a search reads; older pages past it are found by title only.
    #[arg(id = "writer.search", value_name = "SIZE", default_value = SEARCH.as_str())]
    pub search: Size,
    /// The most kept of one writer's pictures between builds.
    #[arg(id = "writer.cache", value_name = "SIZE", default_value = "250MiB")]
    pub cache: Size,
    /// The most kept of all one writer pushes with git.
    #[arg(id = "writer.repo", value_name = "SIZE", default_value = "500MiB")]
    pub repo: Size,
    /// How many changes to their folder a writer can undo.
    #[arg(id = "writer.undo", value_name = "COUNT", default_value = "10")]
    pub undo: NonZeroUsize,
    /// How often one writer's site is built; more wait.
    #[arg(id = "writer.builds", value_name = "RATE", default_value = "30/m")]
    pub builds: Rate,
    /// The most keys one writer may have.
    #[arg(id = "writer.keys", value_name = "COUNT", default_value = "20")]
    pub keys: NonZeroUsize,
    /// How many invites each new writer has to give.
    #[arg(id = "writer.invites", value_name = "COUNT", default_value_t = 3)]
    pub invites: usize,
    /// The most notes a writer is shown on one upload, and on one build.
    #[arg(id = "writer.notes", value_name = "COUNT", default_value_t = Limits::HOSTED.notes)]
    pub notes: usize,
}
