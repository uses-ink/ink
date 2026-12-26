//! Objects built on earlier ones, and the pack that holds them.

#[path = "object.rs"]
mod object;
#[path = "packed.rs"]
mod packed;

use gix_hash::ObjectId;
use gix_object::Kind;
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use object::{Held, Object};
use packed::Packed;

#[derive(Debug, Arbitrary)]
pub struct Plan<'a> {
    objects: Vec<Object<'a>>,
    /// Which of the commits is pushed, and which the folder holds already.
    tip: u8,
    old: Option<u8>,
    /// How many more objects the pack says it has than it does.
    more: Option<i8>,
}

pub struct Made {
    pub pack: Vec<u8>,
    pub tip: ObjectId,
    pub old: Option<ObjectId>,
    /// What the pushed commit and the one before hold, where they are commits that can be read.
    pub new: Option<Held>,
    pub before: Option<Held>,
    /// Whether nothing in it lies, so that it has to be taken.
    pub sound: bool,
}

impl Plan<'_> {
    pub fn make(&self) -> Made {
        let mut packed = Packed::new();
        for object in self.objects.iter().take(24) {
            object.pack(&mut packed);
        }
        // There is always one to push.
        if packed.commits().is_empty() {
            packed.commit(&[]);
        }
        let commits = packed.commits();
        let pick = |at: u8| commits[usize::from(at) % commits.len()];
        let (tip, old) = (pick(self.tip), self.old.map(pick));
        let new = packed.held(tip);
        let before = old.and_then(|old| packed.held(old));
        let more = self.more.unwrap_or(0);
        let fits = |held: &Option<Held>, most| held.as_ref().is_some_and(|held| held.entries <= most);
        let sound = packed.sound
            && more == 0
            && fits(&new, super::FILES)
            && (old.is_none() || fits(&before, usize::MAX))
            && packed.kind(tip) == Kind::Commit;
        let count = u32::try_from(packed.count()).unwrap().saturating_add_signed(more.into());
        Made { pack: packed.end(count), tip: packed.id(tip), old: old.map(|old| packed.id(old)), new, before, sound }
    }
}
