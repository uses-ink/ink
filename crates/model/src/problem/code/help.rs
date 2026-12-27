use std::borrow::Cow;

use unspliced::SCHEMES;

use super::Code;
use crate::{Either, Every, Key, Media, Special};

impl Code {
    /// What the writer can do about it.
    #[must_use]
    pub fn help(self) -> Cow<'static, str> {
        let help = match self {
            Self::NewsletterUnfed => {
                "write a post, a file named yyyy-mm-dd-title.md, or take out feed = false unless you paste posts in by hand"
            }
            Self::MeEffect => "change or take out that entry of me if this is not what you want",
            Self::FileBig => "make it smaller or leave it out",
            Self::FileLink => "send the file itself",
            Self::Token => "revoke it where it was made; in an example, write EXAMPLE or xxxx in it",
            Self::MarkdownSpaced => "put < and > around the name, or rename the file without spaces",
            Self::FileKey => {
                "take it out, or delete the file with rm, and make a new key: whoever saw this one has it. to show one in a post, put words in place of its middle lines"
            }
            Self::FileUnlinked => return Self::unlinked().into(),
            Self::FileDrafts => "nothing to do, unless your site gets too large",
            Self::Unlinked => "name a picture, a file like a pdf, or a folder of them",
            Self::FileGone => "a page that links to it again brings it back, at the same address",
            Self::FileName => "rename it without a backslash or anything invisible",
            Self::FileText => "save it as UTF-8",
            Self::FileNear => "rename it, or leave it if you meant this name",
            Self::FileKind => return Media::kinds().into(),
            Self::FilePage => "a page's name ends in .md; link to a file you mean to hand out",
            Self::FileTwice => "keep one of them",
            Self::FileRoot => "move it up, out of every folder",
            Self::FileDeep => "move it up",
            Self::NameEmpty => "rename it with a letter or a digit",
            Self::NameDate => "name posts yyyy-mm-dd-title.md",
            Self::Updated => "give the day you last changed it: updated: yyyy-mm-dd",
            Self::NameLong => "rename it to something shorter",
            Self::FrontUnused => {
                let (readme, lost, footer) = (Every(Key::README), Every(Key::LOST), Every(Key::FOOTER));
                return format!("a readme takes {readme}; {} {lost}; a footer only {footer}", Special::Lost).into();
            }
            Self::SettingsIdle => return Self::idle().into(),
            Self::FrontBig => "move the text below the closing --- or +++, and leave out what ink does not use",
            Self::FrontSyntax => {
                "fix it there, or on the line above; a value with a colon or a bracket in it needs quotes, like title: \"Gears: a story\""
            }
            Self::FrontOpen => "put a line of only --- above the first key and one below the last; for toml, +++",
            Self::FrontUnknown => return format!("front matter takes {}", Every(Key::WRITING)).into(),
            Self::SettingsUnknown => return Self::unknown().into(),
            Self::FrontValue | Self::SettingsValue => "write it as the key takes it, or leave the key out",
            Self::SettingsUnused => "move it beside the writing it is for, or remove it",
            Self::SettingsSyntax => "fix it there",
            Self::MarkdownHtml => "write it in markdown, or between backticks if it is not meant as html",
            Self::MarkdownForeign => "change it, or put it between backticks if readers should see it as it is",
            Self::MarkdownOpen => "end it with a line of ``` alone",
            Self::MarkdownDeep => "nest lists and quotes less deep",
            Self::FootnoteUnused => "cite it with [^label] in the text, or remove it",
            Self::FootnoteTwice => "give the second one its own label",
            Self::FootnoteMissing => "write the footnote as [^label]: text",
            Self::LinkRefused => return format!("a link starts with {}", Either(SCHEMES)).into(),
            Self::LinkEmpty => "write where it leads, or remove the brackets",
            Self::TitleMore => "move it into the text below",
            Self::LinkMissing | Self::PictureMissing => "check the name, and that the file is in the folder",
            Self::LinkSkipped => "publish that file, or link to something else",
            Self::LinkAnchor => "anchors are headings in lowercase with dashes: ## Part two is #part-two",
            Self::PictureMetadata => {
                return format!(
                    "export it without metadata, or send it as a {}",
                    Either(&Media::PREVIEWS.map(Media::name))
                )
                .into();
            }
            Self::PictureAlt => "say what it shows between the brackets: ![a red bike](bike.png)",
            Self::CodeLang => "nothing to do, unless the name has a slip: rust, js, python and most others are known",
            Self::CardLetters => "put a picture in a page, or name one with image: on top of it",
            Self::CardName => "give the site a title ink can draw, or each page a picture of its own",
            Self::CodeBig => "nothing to do, or split the file",
            Self::CodeLine => "count the lines from 1, as in ```rust {2,4-6}",
            Self::MathCommand => {
                "write it with commands ink has; those that define others, like \\def and \\newcommand, are not among them"
            }
            Self::MathName => "put a space between letters that are multiplied, and quotes around words",
            Self::MathSyntax => "fix it there, or write \\$ for a dollar sign that opens no formula",
            Self::MathBig => "cut it into shorter ones",
            Self::HeadingSkip => "use the level it names, or the one above",
            Self::PictureBroken => "open and save it again in an image editor",
            Self::PictureBig => "send it smaller: every reader's browser would decode every pixel",
            Self::PictureHeavy => "send it smaller, or as a JPEG",
            Self::PicturePart => "export it with its text as paths and its pictures inside it",
            Self::PicturePage => {
                "name a picture file, or a folder of them with a / at its end, or link to it without the !"
            }
            Self::PictureNone => "put pictures right in that folder, in a kind ink takes, or name one that has some",
            Self::PictureLine => {
                "leave an empty line above and below it, and take it out of a link, a heading or a table"
            }
            Self::PictureHttp => "write https:// if that site has it, or send the picture with your files",
            Self::PictureCopy | Self::RouteTaken => "rename one of them",
            Self::RouteDated => "nothing to do, or rename one of them for an address without the date",
            Self::StyleBarred => "copy the rules here, and name fonts readers have; a look brings its own",
            Self::StyleBrace => "close each { with one }",
            Self::AliasTaken => "remove the alias, or rename what has the address",
            Self::TagTaken => "spell the tag another way, or rename what has the address",
            Self::SearchTaken => "rename this file to have your site searched there",
            Self::ListTaken => "rename this file to have the list on several pages",
            Self::TagsTaken => "rename this file to have the tags listed",
        };
        help.into()
    }

    /// What the settings of a folder may say.
    fn idle() -> String {
        let (section, file) = (Every(Key::SECTION), Special::Settings);
        format!("a section takes {section}; the rest is for the {file} of the whole site, or for front matter")
    }

    /// What the settings may say, at the top and in a folder.
    fn unknown() -> String {
        format!("{} takes {}; in a section only {}", Special::Settings, Every(Key::SITE), Every(Key::SECTION))
    }

    /// The two ways a file that nothing links to gets on the site.
    fn unlinked() -> String {
        format!("link to it in a page, or name it under {} in {}", Key::Unlinked, Special::Settings)
    }
}
