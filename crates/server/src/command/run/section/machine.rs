use std::num::NonZeroUsize;

use super::Build;
use clap::Args;
use ink_server::{Error, Share};
use model::Size;
use sysinfo::{MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// Everyone together.
#[derive(Debug, Args)]
#[command(next_help_heading = "machine")]
#[group(skip)]
pub struct Machine {
    /// The most memory all builds and pushes may take together [default: two thirds of what this server may take].
    #[arg(id = "machine.memory", value_name = "SIZE", value_parser = Build::some)]
    memory: Option<Size>,
    /// How many sites are built, or pushes of git read, at once [default: one for each core].
    #[arg(id = "machine.builds", value_name = "COUNT")]
    builds: Option<NonZeroUsize>,
}

/// How that memory is shared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Split {
    /// What all may take together.
    pub all: Size,
    /// How many cores there are.
    pub cores: NonZeroUsize,
    /// How many are at work at once.
    pub builds: NonZeroUsize,
    /// The most each may take.
    pub each: Size,
}

impl Machine {
    /// What a build may take where there is enough.
    const EASE: u64 = 1 << 30;

    /// Shares its memory, so much for `each` build if the host said.
    ///
    /// # Errors
    /// When more is promised to builds than there is, or that is not known.
    pub fn split(&self, each: Option<Size>) -> exn::Result<Split, Error> {
        let here = match self.memory {
            Some(all) => all.0,
            None => Self::here().ok_or(Error::Measure)? / 3 * 2,
        };
        self.of(here, each, std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN))
    }

    /// Shares `all` of it, on so many cores.
    fn of(&self, all: u64, each: Option<Size>, cores: NonZeroUsize) -> exn::Result<Split, Error> {
        let most = Share::most(all);
        let each = each.unwrap_or(Size(Self::EASE.min(most)));
        if each.0 > most {
            exn::bail!(Error::Memory { each, all: Size(all) });
        }
        Ok(Split { all: Size(all), cores, builds: self.builds.unwrap_or(cores), each })
    }

    /// The memory this server may take, when the system says: the machine's, or less when its service or container is given less.
    fn here() -> Option<u64> {
        let mut system = System::new().ok()?;
        system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        let own = Pid::from_u32(std::process::id());
        system.refresh_processes_specifics(ProcessesToUpdate::Some(&[own]), false, ProcessRefreshKind::nothing());
        let given = system.process(own).and_then(sysinfo::Process::cgroup_limits);
        let all = given.map_or(u64::MAX, |given| given.total_memory).min(system.total_memory());
        (all > 0).then_some(all)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use ink_server::Error;
    use model::Size;

    use super::{Machine, Split};

    const GIB: u64 = 1 << 30;

    /// How so much memory is shared on so many cores by a host who said how many builds, and how much each may take.
    fn split(all: u64, cores: usize, builds: Option<usize>, each: Option<u64>) -> exn::Result<Split, Error> {
        let machine = Machine { memory: None, builds: builds.and_then(NonZeroUsize::new) };
        machine.of(all, each.map(Size), NonZeroUsize::new(cores).unwrap())
    }

    fn told(all: u64, cores: usize, builds: Option<usize>, each: Option<u64>) -> (usize, u64) {
        let Split { builds, each, .. } = split(all, cores, builds, each).unwrap();
        (builds.get(), each.0)
    }

    #[test]
    fn one_build_has_two_thirds_of_a_small_machine_at_most() {
        assert_eq!(told(GIB / 2, 1, None, None), (1, GIB / 2 - GIB / 6));
        assert_eq!(told(40 * GIB, 8, None, None), (8, GIB));
    }

    #[test]
    fn what_the_host_says_goes_and_the_rest_follows() {
        assert_eq!(told(3 * GIB, 8, Some(4), None), (4, GIB));
        assert_eq!(told(GIB, 8, None, Some(GIB / 4)), (8, GIB / 4));
    }

    #[test]
    fn more_is_never_promised_than_there_is() {
        let error = split(2 * GIB, 8, None, Some(3 * GIB)).unwrap_err();
        assert!(matches!(&*error, Error::Memory { all: Size(all), .. } if *all == 2 * GIB), "{error:?}");
        assert!(split(3 * GIB, 8, None, Some(2 * GIB)).is_ok());
    }

    #[test]
    fn this_machine_has_some() {
        assert!(Machine::here().unwrap() > 1 << 26);
    }
}
