use std::fmt;

use super::{Guess, Problem};
use crate::{Gone, Key};

/// The start of an address that may hold a whole picture.
struct Brief<'a>(&'a str);

impl Brief<'_> {
    const LONGEST: usize = 80;
}

impl fmt::Display for Brief<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.char_indices().nth(Self::LONGEST) {
            Some((end, _)) => write!(f, "{}…", self.0.get(..end).unwrap_or_default()),
            None => f.write_str(self.0),
        }
    }
}

/// What is wrong, in one sentence that needs no other.
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NewsletterUnfed(why) => why.fmt(f),
            Self::MeEffect(effect) => effect.fmt(f),
            Self::FileBig(over) => over.of_file(f),
            Self::FileLink => f.write_str("symbolic links are not followed"),
            Self::Token(token) if token.summed => {
                write!(f, "this is {}: its checksum is right, and whoever reads this has it", token.maker)
            }
            Self::Token(token) => write!(f, "this looks like {}, and whoever reads this has it", token.maker),
            Self::FileUnlinked => f.write_str("no page shows or links to it, so it is not on your site"),
            Self::FileDrafts(drafts) => Self::each(*drafts, f),
            Self::FileGone(path, still) => Gone(path, *still).fmt(f),
            Self::Unlinked(name, why) => write!(f, "{name} is under {}, {why}", Key::Unlinked),
            Self::FileKey => f.write_str("there is a private key in this, so it is not on your site"),
            Self::FileName => f.write_str("the name is not UTF-8, or holds a backslash or something invisible"),
            Self::FileText => f.write_str("the text is not UTF-8"),
            Self::FileTwice(by) => write!(f, "{by} is used instead, both names mean the same"),
            Self::FileRoot(name) => write!(f, "{name} works only at the top of the folder, so here it does nothing"),
            Self::FileNear(name) => write!(f, "did you mean {name}? ink takes this one like any other file"),
            Self::FilePage(_) => f.write_str("this is a file to link to, not a page, and nothing links to it"),
            Self::FileKind(ending) => ending.fmt(f),
            Self::FileDeep(limit) => write!(f, "more than {limit} folders deep, so it is skipped"),
            Self::NameEmpty(name) => write!(f, "{name} has no letters or digits, so it makes no address"),
            Self::Updated(day) => {
                write!(f, "updated says {day}, which is before the post came out or still to come, so it is not shown")
            }
            Self::NameDate(text) => write!(f, "{text} is not a date, so this is not a post"),
            Self::NameLong(route) => write!(f, "{route} is too long for an address"),
            Self::FrontUnused { key } | Self::SettingsIdle { key } => write!(f, "{key} does nothing in this file"),
            Self::FrontSyntax(_) => f.write_str("front matter does not parse, so the file is left out"),
            Self::FrontOpen(fence) => Self::open(fence.as_deref(), f),
            Self::FrontBig(over) => over.of_settings(f),
            Self::FrontUnknown(Guess { written: key, .. }) | Self::SettingsUnknown(Guess { written: key, .. }) => {
                write!(f, "{key} means nothing to ink")
            }
            Self::FrontValue(misfit) | Self::SettingsValue(misfit) => misfit.fmt(f),
            Self::SettingsUnused => f.write_str("no writing or readme in this folder, so there is nothing to set"),
            Self::SettingsSyntax(_) => f.write_str("settings do not parse, so they count as empty"),
            Self::MarkdownHtml(dropped) => dropped.fmt(f),
            Self::MarkdownForeign(what) => what.fmt(f),
            Self::MarkdownSpaced(_) => f.write_str("spaces in a name need < and > around it, so this shows as written"),
            Self::MarkdownOpen => f.write_str("this code is never closed, so all after it is code too"),
            Self::MarkdownDeep(limit) => write!(f, "nested more than {limit} deep; deeper levels are flattened"),
            Self::FootnoteUnused(label) => write!(f, "footnote [^{label}] is never cited, so it is left out"),
            Self::FootnoteTwice(label) => write!(f, "footnote [^{label}] is written twice, the first is kept"),
            Self::FootnoteMissing(label) => {
                write!(f, "footnote [^{label}] is cited but never written, so it stays as text")
            }
            Self::LinkRefused { link } => write!(f, "link {} refused, kept as text", Brief(link)),
            Self::LinkEmpty => f.write_str("no address between the ( ), so only the words are kept"),
            Self::TitleMore => f.write_str("a title is only words, so the link, picture or footnote in it is left out"),
            Self::LinkMissing(Guess { written: link, .. }) => write!(f, "{link} is not in the folder"),
            Self::LinkSkipped { link, off } => write!(f, "{link} is {off}, so this link is kept as text"),
            Self::LinkAnchor(Guess { written: link, .. }) => write!(f, "{link} names no heading there"),
            Self::PictureBroken { .. } => f.write_str("ink cannot read this picture, so it is left out"),
            Self::PictureMetadata => f.write_str(
                "carries metadata, which can say where it was taken, that ink cannot remove; it is left out",
            ),
            Self::PictureBig { width, height, limit } => {
                write!(f, "{width}x{height} is more than the {limit} pixels a picture may have, so it is left out")
            }
            Self::PictureHeavy { limit } => {
                write!(f, "making it smaller takes more than {limit} of memory, so it is left out")
            }
            Self::PictureMissing(Guess { written: link, .. }) => write!(f, "picture {link} is not in the folder"),
            Self::PictureAlt(link) => Self::silent(link.as_deref(), f),
            Self::CodeLang(Guess { written: lang, .. }) => write!(f, "ink has no colours for {lang}"),
            Self::CardLetters(pages) => {
                write!(f, "cards cannot be drawn in this script yet, so links show no picture (pages: {pages})")
            }
            Self::CardName => f.write_str("cards cannot be drawn with the site's name, so no link to a page shows one"),
            Self::CodeBig => f.write_str("more code than ink colours in one file, so this is shown plain"),
            Self::CodeLine(written, lines) => {
                write!(f, "{{{written}}} does not name lines of the code, which has {lines}")
            }
            Self::MathCommand(name) => write!(f, "{name} is no command ink has, so this formula is shown as written"),
            Self::MathName(name) => write!(f, "{name} is no name of math, so this formula is shown as written"),
            Self::MathSyntax(_) => f.write_str("something in this formula is wrong, so it is shown as written"),
            Self::MathBig => f.write_str("this is more math than ink draws, so it is shown as written"),
            Self::HeadingSkip { next } => write!(f, "this heading skips a level, {next} is the next one down"),
            Self::PicturePart { name } => {
                write!(f, "this drawing is shown without its {name}, which a page cannot show")
            }
            Self::PicturePage(_) | Self::PictureNone(_) | Self::PictureLine(_) | Self::PictureHttp(_) => {
                self.unshown(f)
            }
            Self::PictureCopy(width) => write!(
                f,
                "no copy {width} pixels wide, its address is taken or too long; narrow screens load a larger one"
            ),
            Self::StyleBarred(what) => what.fmt(f),
            Self::StyleBrace => f.write_str("this brace is alone, so browsers drop the rules around it"),
            Self::RouteDated(_)
            | Self::RouteTaken(_)
            | Self::TagTaken(..)
            | Self::ListTaken(_)
            | Self::TagsTaken(_)
            | Self::AliasTaken { .. }
            | Self::SearchTaken(_) => self.taken(f),
        }
    }
}

impl std::error::Error for Problem {}

impl Problem {
    /// Why what is named as a picture shows none.
    fn unshown(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PicturePage(link) => write!(f, "{link} is a page and no picture"),
            Self::PictureNone(link) => write!(f, "{link} has no picture to show"),
            Self::PictureLine(link) => write!(f, "{link} is a folder, which shows its pictures on a line of its own"),
            Self::PictureHttp(link) => write!(f, "{link} is over http, so browsers would not show it"),
            _ => Ok(()),
        }
    }

    /// What has the address that something else wanted.
    fn taken(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RouteDated(by) => write!(f, "{by} has that address, so this post has its date in its own"),
            Self::RouteTaken(by) => write!(f, "{by} has the same address"),
            Self::TagTaken(tag, by) => write!(f, "tag {tag} has no page, {by} has its address"),
            Self::ListTaken(route) => write!(f, "a long list would go on at {route}, and stays on one page"),
            Self::TagsTaken(route) => write!(f, "this is at {route}, so there is no list of all tags"),
            Self::SearchTaken(route) => write!(f, "{route} is a page of yours, so your site has no search"),
            Self::AliasTaken { alias, by } => write!(f, "alias {alias} is left out, {by} has that address"),
            _ => Ok(()),
        }
    }

    /// Front matter with no line to close it, or none to open it.
    fn open(fence: Option<&str>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match fence {
            Some(fence) => write!(f, "no {fence} closes this front matter, so the file is left out"),
            None => f.write_str("front matter goes between two lines of only ---, so the file is left out"),
        }
    }

    /// A file that has one of its own under each draft that shows it.
    fn each(drafts: usize, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{drafts} drafts show it, so it is there once for each, and counts that often")
    }

    /// A picture without a description, maybe the only thing in a link of this name.
    fn silent(link: Option<&str>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("this picture has no description")?;
        link.map_or(Ok(()), |link| write!(f, ", so its link is read out as {link}"))
    }
}
