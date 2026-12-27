mod help;
#[cfg(test)]
mod tests;

use strum::EnumMessage;

use super::Code;

/// How much a problem matters to the writer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum Severity {
    /// ink changed something on purpose; nothing to fix.
    Note,
    /// Something is probably not what the writer meant.
    Warning,
}

impl Code {
    /// What it stands for, in one sentence.
    #[must_use]
    pub fn meaning(self) -> &'static str {
        self.get_documentation().unwrap_or_default()
    }

    /// What several of them are called together, where each says its own beside it.
    #[must_use]
    pub fn many(self) -> &'static str {
        match self {
            Self::FileBig => "files that are too large",
            Self::FileGone => "files that were on your site until now",
            Self::Unlinked => "names under unlinked that put nothing on the site",
            Self::FileTwice | Self::RouteTaken => "files that want one address",
            Self::RouteDated => "posts with a date in their address",
            Self::StyleBarred => "styles and fonts from elsewhere",
            Self::StyleBrace => "braces that are alone",
            Self::FileDeep => "files too many folders deep",
            Self::NameEmpty => "names that leave no address",
            Self::NameDate => "names with dates that do not exist",
            Self::Updated => "days of change that cannot be",
            Self::NameLong => "names that make addresses too long",
            Self::FrontUnused | Self::SettingsIdle => "keys that do nothing here",
            Self::FrontOpen => "front matter without a --- above and below",
            Self::FrontBig => "more settings than a file may hold",
            Self::FrontUnknown | Self::SettingsUnknown => "keys that mean nothing to ink",
            Self::FrontValue | Self::SettingsValue => "values their keys do not take",
            Self::MarkdownSpaced => "names with spaces between brackets",
            Self::MarkdownHtml => "html left out",
            Self::MarkdownDeep => "text nested too deep",
            Self::MarkdownForeign => "marks of other programs",
            Self::MarkdownOpen => "code that is never closed",
            Self::FootnoteUnused => "footnotes nothing cites",
            Self::FootnoteTwice => "footnotes written twice",
            Self::FootnoteMissing => "footnotes that are not written",
            Self::LinkRefused => "links ink does not take",
            Self::LinkEmpty => "links with no address",
            Self::TitleMore => "titles that are more than words",
            Self::LinkMissing => "links to files that are not in the folder",
            Self::LinkSkipped => "links to files that are not on the site",
            Self::LinkAnchor => "links to headings that are not there",
            Self::PictureMissing => "pictures that are not in the folder",
            Self::PictureAlt => "pictures with no description",
            Self::PictureBig => "pictures with too many pixels",
            Self::PictureHeavy => "pictures that take too much memory",
            Self::PicturePart => "drawings of which something is left out",
            Self::PicturePage => "pictures that lead to pages",
            Self::PictureNone => "folders with no picture to show",
            Self::PictureLine => "folders shown among other words",
            Self::PictureHttp => "pictures over http, which browsers do not show",
            Self::FilePage => "text files that are no pages",
            Self::PictureCopy => "pictures whose smaller copies have no place",
            Self::CodeLang => "code in languages ink does not know",
            Self::CardLetters => "titles with no card",
            Self::CardName => "names with no card",
            Self::NewsletterUnfed => "newsletters with nothing to mail",
            Self::MeEffect => "entries of me, and what each does",
            Self::CodeBig => "code too long to colour",
            Self::CodeLine => "lines of code pointed at that are not there",
            Self::MathCommand => "commands ink does not have in formulas",
            Self::MathName => "names that mean nothing in formulas",
            Self::MathSyntax => "formulas with something wrong in them",
            Self::MathBig => "formulas that are too much to draw",
            Self::HeadingSkip => "headings that skip a level",
            Self::AliasTaken => "aliases of addresses that are taken",
            Self::TagTaken => "tags without a page",
            Self::SearchTaken => "files where the search would be",
            Self::ListTaken => "files where a list would go on",
            Self::Token
            | Self::FileKey
            | Self::FileUnlinked
            | Self::FileDrafts
            | Self::FileLink
            | Self::FileName
            | Self::FileText
            | Self::FileRoot
            | Self::FileKind
            | Self::FileNear
            | Self::TagsTaken
            | Self::FrontSyntax
            | Self::SettingsUnused
            | Self::SettingsSyntax
            | Self::PictureMetadata
            | Self::PictureBroken => self.meaning(),
        }
    }

    /// How much it matters.
    #[must_use]
    pub fn severity(self) -> Severity {
        if matches!(
            self,
            Self::MarkdownHtml
                | Self::FileLink
                | Self::FileUnlinked
                | Self::FileDrafts
                | Self::PictureCopy
                | Self::CodeLang
                | Self::CodeBig
                | Self::CardLetters
                | Self::CardName
                | Self::NewsletterUnfed
                | Self::MeEffect
                | Self::RouteDated
                | Self::SearchTaken
        ) {
            Severity::Note
        } else {
            Severity::Warning
        }
    }
}
