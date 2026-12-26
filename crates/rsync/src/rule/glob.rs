use regex_automata::meta::{BuildError, Config, Regex};
use regex_syntax::hir::{Class, ClassBytes, ClassBytesRange, Hir, Look, Repetition};

/// One pattern of a rule. The pattern itself becomes a regex, which takes no longer for a
/// hostile one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glob {
    seen: Seen,
    /// It fits folders only.
    folders: bool,
    /// It ends in `***`, and so fits a folder and all in it.
    within: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seen {
    /// The name, or any end of it that starts after a slash.
    Whole,
    /// The whole name after a slash, so that `**/a` fits `a`.
    Slashed,
}

/// Why a pattern cannot be followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Misread {
    /// It is none.
    Broken,
    /// It takes more memory than is left for rules.
    Big,
}

impl From<BuildError> for Misread {
    fn from(error: BuildError) -> Self {
        if error.size_limit().is_some() { Self::Big } else { Self::Broken }
    }
}

impl Glob {
    /// Reads a pattern whose regex may take `most` bytes.
    pub fn read(pattern: &[u8], most: usize) -> Result<(Self, Regex), Misread> {
        let (pattern, folders) = match pattern {
            [some @ .., b'/'] => (some, true),
            _ => (pattern, false),
        };
        let has = |part: &[u8]| pattern.windows(part.len()).any(|window| window == part);
        let deep = has(b"**");
        let wild = has(b"*") || has(b"[") || has(b"?");
        let seen = match pattern {
            [b'*', b'*', ..] => Seen::Slashed,
            _ => Seen::Whole,
        };
        let (rooted, pattern) = match pattern {
            [b'/', rest @ ..] => (true, rest),
            _ => (false, pattern),
        };
        let any = || Self::many(Hir::class(Class::Bytes(ClassBytes::new([ClassBytesRange::new(0, 0xff)]))));
        let mut parts = vec![Hir::look(Look::Start)];
        if !rooted && seen == Seen::Whole {
            // It may start after any slash.
            let above = Hir::concat(vec![any(), Hir::literal(*b"/")]);
            parts.push(Hir::repetition(Repetition { min: 0, max: Some(1), greedy: true, sub: Box::new(above) }));
        }
        if wild {
            let mut rest = pattern;
            while !rest.is_empty() {
                let (part, after) = Self::part(rest, any).ok_or(Misread::Broken)?;
                parts.push(part);
                rest = after;
            }
        } else {
            parts.push(Hir::literal(pattern.to_vec()));
        }
        parts.push(Hir::look(Look::End));
        let config = Config::new().utf8_empty(false).nfa_size_limit(Some(most));
        let regex = Regex::builder().configure(config).build_from_hir(&Hir::concat(parts))?;
        Ok((Self { seen, folders, within: deep && pattern.ends_with(b"***") }, regex))
    }

    /// Whether a name fits.
    pub fn fits(self, regex: &Regex, name: &[u8], folder: bool) -> bool {
        if self.folders && !folder {
            return false;
        }
        let end: &[u8] = if self.within && folder { b"/" } else { b"" };
        match self.seen {
            Seen::Whole => regex.is_match(&[name, end].concat()),
            Seen::Slashed => regex.is_match(&[b"/", name, end].concat()),
        }
    }

    /// The first part of a pattern, and what is after it; `None` when it is broken.
    fn part(pattern: &[u8], any: impl Fn() -> Hir) -> Option<(Hir, &[u8])> {
        Some(match pattern {
            [] => return None,
            [b'*', b'*', rest @ ..] => (any(), rest),
            [b'*', rest @ ..] => (Self::many(Self::but_slash(ClassBytes::empty())), rest),
            [b'?', rest @ ..] => (Self::but_slash(ClassBytes::empty()), rest),
            [b'[', rest @ ..] => Self::set(rest)?,
            [b'\\', byte, rest @ ..] | [byte, rest @ ..] => (Hir::literal([*byte]), rest),
        })
    }

    /// Reads a set from after its `[`.
    fn set(pattern: &[u8]) -> Option<(Hir, &[u8])> {
        let (not, mut rest) = match pattern {
            [b'!' | b'^', rest @ ..] => (true, rest),
            _ => (false, pattern),
        };
        let mut set = ClassBytes::empty();
        let mut first = true;
        loop {
            let (from, after) = match rest {
                [b']', after @ ..] if !first => {
                    rest = after;
                    break;
                }
                // `[:alpha:]` and its like.
                [b'[', b':', ..] | [] => return None,
                [b'\\', byte, after @ ..] | [byte, after @ ..] => (*byte, after),
            };
            let (to, after) = match after {
                [b'-', b']', ..] => (from, after),
                [b'-', b'\\', to, after @ ..] | [b'-', to, after @ ..] => (*to, after),
                _ => (from, after),
            };
            if from <= to {
                set.push(ClassBytesRange::new(from, to));
            }
            (first, rest) = (false, after);
        }
        if !not {
            set.negate();
        }
        Some((Self::but_slash(set), rest))
    }

    /// Any one byte but a slash and those of `not`.
    fn but_slash(mut not: ClassBytes) -> Hir {
        not.push(ClassBytesRange::new(b'/', b'/'));
        not.negate();
        Hir::class(Class::Bytes(not))
    }

    fn many(one: Hir) -> Hir {
        Hir::repetition(Repetition { min: 0, max: None, greedy: true, sub: Box::new(one) })
    }
}
