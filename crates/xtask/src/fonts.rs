use std::path::Path;
use std::process::Command;

use look::Script;

use crate::tool::Tool;

/// A font as its makers publish it, and what ink keeps of it.
pub struct Source {
    /// The file in `crates/look/fonts/source`.
    file: &'static str,
    /// The name of the files made from it.
    name: &'static str,
    /// The part of each axis the sheets use; the rest is most of a variable font's weight.
    axes: &'static [&'static str],
    /// The files made from it.
    scripts: &'static [Script],
}

/// The tool, at one version, so the files are the same whoever makes them.
const TOOL: &str = "fonttools[woff]==4.62.1";

const ALL: &[Script] = &[Script::English, Script::Latin, Script::Rest];

const SOURCES: [Source; 10] = [
    Source { file: "Literata.woff2", name: "literata", axes: &["wght=400:700", "opsz=12:36"], scripts: ALL },
    Source {
        file: "Literata-Italic.woff2",
        name: "literata-italic",
        axes: &["wght=400:700", "opsz=12:36"],
        scripts: ALL,
    },
    Source {
        file: "ShantellSans.woff2",
        name: "shantell",
        axes: &["wght=400:750", "INFM=30:100", "BNCE=10:60", "SPAC=0"],
        scripts: ALL,
    },
    Source { file: "Newsreader.ttf", name: "newsreader", axes: &["wght=400:700", "opsz=14:24"], scripts: ALL },
    Source {
        file: "Newsreader-Italic.ttf",
        name: "newsreader-italic",
        axes: &["wght=400:700", "opsz=14:24"],
        scripts: ALL,
    },
    Source {
        file: "BricolageGrotesque.ttf",
        name: "bricolage",
        axes: &["wght=700:800", "wdth=75", "opsz=96"],
        scripts: ALL,
    },
    Source { file: "InstrumentSans.ttf", name: "instrument", axes: &["wght=400:700", "wdth=100"], scripts: ALL },
    Source {
        file: "InstrumentSans-Italic.ttf",
        name: "instrument-italic",
        axes: &["wght=400:700", "wdth=100"],
        scripts: ALL,
    },
    Source { file: "JetBrainsMono.ttf", name: "jetbrains", axes: &["wght=500:700"], scripts: &[Script::Latin] },
    Source { file: "ComicMono.woff2", name: "comic-mono", axes: &[], scripts: &[Script::Latin] },
];

impl Source {
    /// Cuts every font into the files the looks serve.
    pub fn cut(root: &Path) -> std::io::Result<()> {
        let fonts = root.join("crates/look/fonts");
        let work = tempfile::tempdir()?;
        for source in &SOURCES {
            for script in source.scripts {
                source.file(&fonts, work.path(), *script)?;
            }
        }
        Ok(())
    }

    fn file(&self, fonts: &Path, work: &Path, script: Script) -> std::io::Result<()> {
        let (fewer, narrow) = (work.join("fewer.ttf"), work.join("narrow.ttf"));
        let whole = fonts.join("source").join(self.file);
        let name = match script {
            Script::English => format!("{}-english", self.name),
            Script::Latin => self.name.to_owned(),
            Script::Rest => format!("{}-rest", self.name),
        };
        Tool(
            Command::new("uvx")
                .args(["--from", TOOL, "pyftsubset"])
                .arg(whole)
                .args([format!("--unicodes={script}"), format!("--output-file={}", fewer.display())]),
        )
        .said()?;
        let cut = if self.axes.is_empty() {
            fewer
        } else {
            let instancer = ["--from", TOOL, "fonttools", "varLib.instancer"];
            Tool(Command::new("uvx").args(instancer).arg(fewer).args(self.axes).arg("-o").arg(&narrow)).said()?;
            narrow
        };
        let compress = ["--from", TOOL, "fonttools", "ttLib.woff2", "compress", "-o"];
        // The sheets name a font by what it holds: a test of `look` says which routes they must have now.
        let packed = fonts.join(name).with_extension("woff2");
        Tool(Command::new("uvx").args(compress).arg(packed).arg(cut)).said()?;
        Ok(())
    }
}
