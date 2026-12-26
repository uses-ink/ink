use std::io;

use landlock::{
    ABI, Access as _, AccessFs, AccessNet, BitFlags, CompatLevel, Compatible as _, LandlockStatus, PathBeneath, PathFd,
    PathFdError, RestrictionStatus, Ruleset, RulesetAttr as _, RulesetCreatedAttr as _, RulesetError, Scope,
    make_bitflags,
};
use model::Confine;

use super::Reach;
use super::calls::Calls;

impl Reach {
    /// What landlock must hold: files. Linux has it since 5.19. What later ones hold beside it, [`Calls`] refuses on
    /// all of them.
    const LEAST: ABI = ABI::V2;
    /// What it holds as far as the system can.
    const MOST: ABI = ABI::V10;

    /// Keeps this thread to these folders, and gives back all that is not held.
    ///
    /// # Errors
    /// When a folder is not there: then nothing is held.
    pub(super) fn keep(&self, confine: Confine) -> io::Result<Vec<io::Error>> {
        self.within(confine, Self::MOST)
    }

    /// The same, on a system whose landlock is no newer than `most`.
    pub(super) fn within(&self, confine: Confine, most: ABI) -> io::Result<Vec<io::Error>> {
        let look: BitFlags<AccessFs> = make_bitflags!(AccessFs::{ReadFile | ReadDir});
        let change = make_bitflags!(AccessFs::{
            WriteFile | Truncate | MakeReg | MakeDir | RemoveFile | RemoveDir | Refer
        });
        let read = self.read.iter().map(|folder| (folder, look));
        let write = self.write.iter().map(|folder| (folder, (look | change) & AccessFs::from_all(most)));
        let rules = read.chain(write).map(|(folder, access)| Ok(PathBeneath::new(PathFd::new(folder)?, access)));
        let rules = rules.collect::<Result<Vec<_>, PathFdError>>().map_err(io::Error::other)?;
        // When memory is short, this goes before the server that started it.
        let first = std::fs::write("/proc/self/oom_score_adj", "1000");
        let files = Self::hold(rules, confine, most).map_err(io::Error::other).and_then(|held| Self::enough(&held));
        // Each is worth having without the others.
        let calls = Calls::refuse();
        Ok([first, files, calls].into_iter().filter_map(Result::err).collect())
    }

    /// Lets no thread of this process start another.
    ///
    /// # Errors
    /// When the system cannot.
    pub(super) fn close() -> io::Result<()> {
        Calls::close()
    }

    fn hold(rules: Vec<PathBeneath<PathFd>>, confine: Confine, most: ABI) -> Result<RestrictionStatus, RulesetError> {
        let level = if confine == Confine::Full { CompatLevel::HardRequirement } else { CompatLevel::BestEffort };
        let mut set = Ruleset::default().set_compatibility(level).handle_access(AccessFs::from_all(Self::LEAST))?;
        if most > Self::LEAST {
            set = set
                .set_compatibility(CompatLevel::BestEffort)
                .handle_access(AccessFs::from_all(most))?
                .handle_access(AccessNet::from_all(most))?
                .scope(Scope::from_all(most))?;
        }
        let set = set.set_compatibility(CompatLevel::BestEffort).create()?;
        set.add_rules(rules.into_iter().map(Ok::<_, RulesetError>))?.restrict_self()
    }

    /// Whether what is held is as much as it must be.
    fn enough(held: &RestrictionStatus) -> io::Result<()> {
        match held.landlock {
            LandlockStatus::Available { effective_abi, .. } if effective_abi >= Self::LEAST => Ok(()),
            _ => Err(io::ErrorKind::Unsupported.into()),
        }
    }
}
