use bitflags::bitflags;

bitflags! {
    /// What is said of an entry, or left out since the one before had the same. A few mean something else to other
    /// versions.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Marks: u32 {
        const TOP = 1;
        const SAME_MODE = 1 << 1;
        const MORE = 1 << 2;
        const SAME_OWNER = 1 << 3;
        const SAME_GROUP = 1 << 4;
        const SAME_NAME = 1 << 5;
        const LONG_NAME = 1 << 6;
        const SAME_TIME = 1 << 7;
        /// The same major number for a device, and for a folder that not all in it is sent.
        const SAME_MAJOR = 1 << 8;
        const LINKED = 1 << 9;
        const OWNER_NAME = 1 << 10;
        /// The name of the group follows, and before 30 that a minor number is short.
        const GROUP_NAME = 1 << 11;
        /// With `MORE` alone, the end of the list and a failure.
        const FAILED = 1 << 12;
        const NANOS = 1 << 13;
        const SAME_VISIT = 1 << 14;
        const _ = !0;
    }
}
