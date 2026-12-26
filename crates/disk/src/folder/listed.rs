use cap_std::fs::OpenOptions;

/// A file that was a file when its folder was listed.
pub struct Listed;

impl Listed {
    /// How it is opened: without waiting or following, or a pipe put in its place would hold ink up and a link lead away.
    /// Windows has neither flag, and nothing outside the folder is opened there either.
    pub fn options() -> OpenOptions {
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use cap_std::fs::OpenOptionsExt as _;
            let how = rustix::fs::OFlags::NONBLOCK | rustix::fs::OFlags::NOFOLLOW;
            options.custom_flags(how.bits().cast_signed());
        }
        options
    }

    /// Whether opening it failed for the link it has become.
    #[cfg(unix)]
    pub fn met_a_link(error: &std::io::Error) -> bool {
        rustix::io::Errno::from_io_error(error) == Some(rustix::io::Errno::LOOP)
    }

    #[cfg(not(unix))]
    pub fn met_a_link(_: &std::io::Error) -> bool {
        false
    }
}
