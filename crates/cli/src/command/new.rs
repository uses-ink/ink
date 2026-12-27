mod locale;
mod settings;

use camino::Utf8PathBuf;
use clap::{Args, ValueHint};
use disk::Fresh;
use exn::ResultExt;
use jiff::Timestamp;
use model::{Key, Lang, Path, Quoted, Special, Zone};

use super::Source;
use crate::error::Error;
use crate::told::Told;
use locale::Locale;
use settings::Commented;

#[derive(Debug, Args)]
pub struct New {
    /// The folder to start it in; it is made, or is empty.
    #[arg(value_parser = super::folder(), value_hint = ValueHint::DirPath)]
    folder: Utf8PathBuf,
}

impl New {
    /// What the first post says.
    const POST: &'static str = include_str!("new/post.md");

    pub fn run(self) -> exn::Result<(), Error> {
        let failed = || Error::New { path: self.folder.clone() };
        let post = Self::post(Source::now()).or_raise(failed)?;
        let lang = Locale::lang();
        let settings = Commented { lang: lang.clone() }.to_string();
        let files = [(&post, Self::POST.as_bytes()), (&Special::Settings.path(), settings.as_bytes())];
        Fresh::new(&self.folder).fill(files).or_raise(failed)?;
        self.told(&post, lang.as_ref()).print();
        Ok(())
    }

    /// The name of a post made at `now`, which is what makes it one: of the day in the zone a new site counts by, or
    /// it could wait for a day that has begun here and not there.
    fn post(now: Timestamp) -> Result<Path, model::PathError> {
        format!("{}-hello.md", Zone::UTC.day(now)).parse()
    }

    /// What was made and what to do with it, and which language was taken for the writer's.
    fn told(&self, post: &Path, lang: Option<&Lang>) -> Told {
        let here = self.folder.as_str() == ".";
        let folder = Quoted::path(self.folder.as_str());
        let ink = |word| {
            let mut words = vec!["ink", word];
            words.extend((!here).then_some(folder.as_ref()));
            Quoted::line(&words)
        };
        let made = format!("{post} and {}", Special::Settings);
        let next = [(ink("serve"), "see it in a browser"), (ink("check"), "what needs a hand")];
        let told = Told::done(self.folder.as_str(), made);
        let told = match lang {
            Some(lang) => told.line(Self::spoken(lang)).gap(),
            None => told,
        };
        told.next(next)
    }

    fn spoken(lang: &Lang) -> String {
        let (key, lang, file) = (Key::Lang, lang.as_str(), Special::Settings);
        format!("{key} = \"{lang}\", from this computer: change it in {file} if you write in another")
    }
}

#[cfg(test)]
mod tests {
    use super::New;

    #[test]
    fn the_first_post_is_of_the_day_its_site_counts_by() {
        // Half past eight on the 27th in Tokyo, where the site counts by the 26th.
        let now = "2026-12-26T23:30:00Z".parse().unwrap();
        assert_eq!(New::post(now).unwrap().as_str(), "2026-12-26-hello.md");
    }
}
