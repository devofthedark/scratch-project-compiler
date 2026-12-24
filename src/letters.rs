//! Tells upper and lower case apart, which none of Scratch's blocks for text do.
//!
//! Scratch does look for sprites by their exact name, though. A project that needs it gets a hidden sprite called
//! "abcdef...", and to find out about the letter in the middle of "abCdef...", a script asks for the costume number of
//! the sprite with that name. It is 1 if the letter is the lower case one, and 0 if there is no such sprite. Unlike
//! switching to a costume with that name, this changes nothing, works in every sprite, and does not take a frame.
//!
//! To change the case of a letter, scripts look it up in a list, which finds both cases, and take the same item of a
//! list with the other case. That does not need the sprite.

use std::ops::RangeInclusive;

use crate::lower::VarRef;
use crate::sema::Type;

/// Where to look for letters: Latin, with the ones of European languages and Vietnamese, then Greek and Cyrillic.
/// Every letter makes all the names longer, so this leaves out the rest of Unicode.
const RANGES: [RangeInclusive<char>; 8] =
    ['a'..='z', 'ß'..='ſ', 'ơ'..='ơ', 'ư'..='ư', 'ά'..='ώ', 'а'..='џ', 'ґ'..='ґ', 'ạ'..='ỹ'];

/// The name of the hidden sprite: every lower case letter that has an upper case one.
pub fn sprite_name() -> String {
    let has_upper_case = |letter: &char| {
        // The upper case of this one is usually written "SS".
        *letter == 'ß'
            || is_one(letter.to_uppercase(), |upper| {
                upper != *letter && is_one(upper.to_lowercase(), |c| c == *letter)
            })
    };
    RANGES.into_iter().flatten().filter(|letter| letter.is_lowercase() && has_upper_case(letter)).collect()
}

/// Lower case letters that are not in the name, because the upper case one belongs to another letter, as with the two
/// small sigmas, or takes two characters. The last one is what the capital "İ" of Turkish turns into.
fn other_letters() -> Vec<String> {
    let name = sprite_name();
    let changes =
        |letter: &char| letter.is_lowercase() && !is_one(letter.to_uppercase(), |upper| upper == *letter);
    let others = RANGES.into_iter().flatten().filter(|letter| changes(letter) && !name.contains(*letter));
    others.map(String::from).chain(["i\u{307}".into()]).collect()
}

fn is_one(mut letters: impl Iterator<Item = char>, test: impl Fn(char) -> bool) -> bool {
    letters.next().is_some_and(test) && letters.next().is_none()
}

/// Lists of the stage, which every script can use. The project only has the ones that a script needs.
pub struct Lists {
    /// The letters in the name of the sprite, and then the other ones that have an upper case. All are lower case.
    pub letters: VarRef,
    /// The same letters in upper case.
    pub capitals: VarRef,
    /// The part of the name in front of each letter, and the part behind it.
    pub before: VarRef,
    pub after: VarRef,
}

pub fn lists() -> Lists {
    // The spaces keep these apart from the names in scripts.
    let list =
        |name: &str| VarRef { name: name.into(), id: format!(".:{name}"), ty: Type::Str, is_list: true };
    Lists {
        letters: list("all letters"),
        capitals: list("capital letters"),
        before: list("letters before"),
        after: list("letters after"),
    }
}

impl Lists {
    /// Each list with its items.
    pub fn with_items(self) -> [(VarRef, Vec<String>); 4] {
        let name = sprite_name();
        let split = |part: fn(&str, usize, char) -> &str| {
            name.char_indices().map(|(at, letter)| part(&name, at, letter).to_owned()).collect()
        };
        let letters: Vec<String> = name.chars().map(String::from).chain(other_letters()).collect();
        let capital =
            |letter: &String| if letter == "i\u{307}" { "İ".into() } else { letter.to_uppercase() };
        [
            (self.capitals, letters.iter().map(capital).collect()),
            (self.letters, letters),
            (self.before, split(|name, at, _| &name[..at])),
            (self.after, split(|name, at, letter| &name[at + letter.len_utf8()..])),
        ]
    }
}

/// Whether no other text differs from this one only in upper and lower case.
pub fn is_caseless(text: &str) -> bool {
    text.chars()
        .all(|c| is_one(c.to_lowercase(), |lower| lower == c) && is_one(c.to_uppercase(), |upper| upper == c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_has_every_letter_once() {
        let name = sprite_name();
        assert!(name.starts_with("abcdefghijklmnopqrstuvwxyzß"), "{name}");
        for letter in ['é', 'ÿ', 'ž', 'ơ', 'ế', 'ω', 'я', 'ї', 'ґ'] {
            assert_eq!(name.matches(letter).count(), 1, "{letter}");
        }
        // These have no upper case letter of their own.
        for letter in ['ı', 'ŉ', 'ſ', 'ς', 'ĸ', '÷'] {
            assert!(!name.contains(letter), "{letter}");
        }
    }

    #[test]
    fn the_parts_give_the_name() {
        let [_, (_, letters), (_, before), (_, after)] = lists().with_items();
        assert_eq!((sprite_name().chars().count(), before.len()), (after.len(), after.len()));
        for ((letter, before), after) in letters.iter().zip(&before).zip(&after) {
            assert_eq!(format!("{before}{letter}{after}"), sprite_name());
        }
    }

    #[test]
    fn capitals_belong_to_the_letters() {
        let [(_, capitals), (_, letters), ..] = lists().with_items();
        assert_eq!(capitals.len(), letters.len());
        let capital = |letter: &str| &capitals[letters.iter().position(|other| other == letter).unwrap()][..];
        for (letter, upper) in [
            ("a", "A"),
            ("é", "É"),
            ("ß", "SS"),
            ("ς", "Σ"),
            ("σ", "Σ"),
            ("ÿ", "Ÿ"),
            ("ı", "I"),
            ("i\u{307}", "İ"),
        ] {
            assert_eq!(capital(letter), upper, "{letter}");
        }
        for (letter, upper) in letters.iter().zip(&capitals) {
            assert!(letter != upper && !is_caseless(letter), "{letter}");
        }
    }

    #[test]
    fn caseless_texts() {
        for text in ["", "07", "1.5", " ?!", "日本", "שלום"] {
            assert!(is_caseless(text), "{text}");
        }
        for text in ["a", "A", "1e5", "É", "ß", "ǅ", "Σ", "ς"] {
            assert!(!is_caseless(text), "{text}");
        }
    }
}
