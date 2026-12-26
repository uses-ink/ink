use model::math::{Place, Role};
use unicode_math_class::MathClass;

/// What a letter or sign does in a formula when nothing else is said of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Stands for something.
    Letter,
    /// Does something with what is beside it.
    Sign(Role),
}

impl Class {
    /// Some signs are not in the table of Unicode, or stand alone where it has them between two parts.
    pub fn of(letter: char) -> Self {
        match letter {
            'a'..='z'
            | 'A'..='Z'
            | '0'..='9'
            | '.'
            | '/'
            | '!'
            | '?'
            | '@'
            | '"'
            | '`'
            | '\''
            | '⋯'
            | '⋱'
            | '⋰'
            | '⋮'
            | '⊥'
            | 'α'..='ω'
            | '…'
            | '∞' => Self::Letter,
            '+' | '-' | '*' | '⅋' | '⟇' | '−' | '∗' | '±' | '×' | '⋅' => Self::Sign(Role::Binary),
            '=' | '<' | '>' | ':' | '≤' | '≥' | '≠' | '≈' | '≔' | '→' | '←' | '⇒' | '∈' => {
                Self::Sign(Role::Relation)
            }
            '(' | '[' | '{' | '⎰' | '⟅' => Self::Sign(Role::Open),
            ')' | ']' | '}' | '⎱' | '⟆' => Self::Sign(Role::Close),
            ',' | ';' | '|' => Self::Sign(Role::Plain),
            '∑' | '∏' | '∫' => Self::Sign(Role::Large),
            other => Self::looked(other),
        }
    }

    /// What the table of Unicode says. It is searched, so `of` has the signs that are in most formulas before it.
    fn looked(letter: char) -> Self {
        match unicode_math_class::class(letter) {
            Some(MathClass::Binary | MathClass::Vary) => Self::Sign(Role::Binary),
            Some(MathClass::Relation) => Self::Sign(Role::Relation),
            Some(MathClass::Large) => Self::Sign(Role::Large),
            Some(MathClass::Opening) => Self::Sign(Role::Open),
            Some(MathClass::Closing) => Self::Sign(Role::Close),
            Some(MathClass::Fence | MathClass::Punctuation) => Self::Sign(Role::Plain),
            _ => Self::Letter,
        }
    }

    /// Where the scripts of a large sign go: integrals have theirs beside them.
    pub const fn place(letter: char) -> Place {
        if matches!(letter, '∫'..='∳' | '⨋'..='⨜') { Place::Beside } else { Place::Movable }
    }
}

#[cfg(test)]
mod tests {
    use super::Class;

    #[test]
    fn signs_known_by_heart_are_as_the_table_of_unicode_has_them() {
        let letters = ('α'..='ω').chain("…∞−∗±×⋅≤≥≠≈≔→←⇒∈∑∏∫".chars());
        assert_eq!(letters.filter(|letter| Class::of(*letter) != Class::looked(*letter)).collect::<String>(), "");
    }
}
