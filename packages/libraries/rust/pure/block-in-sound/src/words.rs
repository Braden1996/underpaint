//! When each word of a recording is said, and which cuts of a film fall on one.

use serde::Serialize;

/// Seconds by which a cut may reach into a word. Nobody hears so little.
const GRAZE: f32 = 0.04;
/// The shortest silence between two words that a cut can use, in seconds.
const PAUSE: f32 = 0.06;
/// Nobody says a word in less. The recording has other words there.
const SHORTEST: f32 = 0.04;
/// What an aligner writes for a word that its dictionary does not have.
const UNKNOWN: &str = "<unk>";

/// A word, and the seconds of the recording in which it is said.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Word {
    pub word: String,
    pub start: f32,
    pub end: f32,
    /// The dictionary has no such word, or it is too short to have been said. Somebody should listen to it.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pub doubtful: bool,
}

/// A cut that falls on a word.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Broken {
    pub cut: f32,
    pub word: String,
    pub start: f32,
    pub end: f32,
    /// The nearest second at which nobody speaks.
    pub free: f32,
}

/// The words of a script as they are written, with the signs round them, so that they can stand in a caption.
pub fn script(text: &str) -> Vec<String> {
    let text = text.replace('\u{2019}', "'");
    text.split_whitespace().filter(|word| word.contains(char::is_alphanumeric)).map(str::to_owned).collect()
}

/// What is said of a word: "well-known" is two parts, and signs are none.
pub fn parts(word: &str) -> impl Iterator<Item = &str> {
    let parts = word.split(|sign: char| !sign.is_alphanumeric() && sign != '\'');
    parts.map(|part| part.trim_matches('\'')).filter(|part| !part.is_empty())
}

fn letters(word: &str) -> String {
    word.chars().filter(|sign| sign.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Gives the words of a script the seconds that an aligner found. An aligner splits "I'd" into two, and they become one
/// word again here. The answer is the first word of the script that was not found, when there is one.
pub fn timed(script: &[String], found: &[(f32, f32, String)]) -> Result<Vec<Word>, String> {
    let mut heard = found.iter().filter(|(.., part)| !part.is_empty() && part != "<eps>").peekable();
    let mut hear = |part: &str| {
        let wanted = letters(part);
        let (start, last, first) = heard.next()?;
        let known = first != UNKNOWN;
        let (mut end, mut said) = (*last, letters(first));
        while let Some((_, to, next)) = heard.peek().filter(|(.., next)| next.starts_with('\'')) {
            if said == wanted || !wanted.ends_with(&letters(next)) {
                break;
            }
            said.push_str(&letters(next));
            end = *to;
            heard.next();
        }
        (!known || said == wanted).then_some((*start, end, known))
    };
    let word = |word: &String| {
        let heard: Option<Vec<(f32, f32, bool)>> = parts(word).map(&mut hear).collect();
        let heard = heard.ok_or_else(|| word.clone())?;
        let (Some((start, ..)), Some((_, end, _))) = (heard.first(), heard.last()) else { return Err(word.clone()) };
        let doubtful = heard.iter().any(|(start, end, known)| !known || end - start < SHORTEST);
        Ok(Word { word: word.clone(), start: *start, end: *end, doubtful })
    };
    script.iter().map(word).collect()
}

/// Every cut that falls on a word.
pub fn broken(words: &[Word], cuts: &[f32]) -> Vec<Broken> {
    let on = |cut: &f32| {
        let word = words.iter().find(|word| word.start + GRAZE < *cut && *cut < word.end - GRAZE)?;
        let Word { word, start, end, .. } = word.clone();
        Some(Broken { cut: *cut, word, start, end, free: free(words, *cut) })
    };
    cuts.iter().filter_map(on).collect()
}

/// The second nearest to this one at which nobody speaks.
fn free(words: &[Word], cut: f32) -> f32 {
    let before = words.first().map(|word| word.start);
    let after = words.last().map(|word| word.end);
    let pauses = words.iter().zip(words.iter().skip(1)).map(|(one, next)| (one.end, next.start));
    let inner = pauses.filter(|(from, to)| to - from >= PAUSE).map(|(from, to)| cut.clamp(from, to));
    let all = before.into_iter().chain(after).chain(inner);
    all.min_by(|one, other| (one - cut).abs().total_cmp(&(other - cut).abs())).unwrap_or(cut)
}

#[cfg(test)]
mod tests {
    use super::{Word, broken, script, timed};

    fn found(parts: &[(f32, f32, &str)]) -> Vec<(f32, f32, String)> {
        parts.iter().map(|(start, end, part)| (*start, *end, (*part).to_owned())).collect()
    }

    fn said() -> Vec<Word> {
        let parts = [
            (0.0, 0.5, "<eps>"),
            (0.5, 0.6, "i"),
            (0.6, 0.65, "'d"),
            (0.65, 1.0, "move"),
            (1.0, 1.4, "<eps>"),
            (1.4, 1.8, "<unk>"),
            (1.8, 1.9, "'s"),
            (1.9, 1.92, "wall"),
            (1.92, 2.2, "wall"),
        ];
        timed(&script("I\u{2019}d move \u{2014} Zorblax's wall-wall."), &found(&parts)).unwrap()
    }

    #[test]
    fn the_words_of_the_script_get_the_seconds_of_the_recording() {
        let words = said();
        let names: Vec<(&str, f32, f32)> =
            words.iter().map(|word| (word.word.as_str(), word.start, word.end)).collect();
        assert_eq!(names, [("I'd", 0.5, 0.65), ("move", 0.65, 1.0), ("Zorblax's", 1.4, 1.9), ("wall-wall.", 1.9, 2.2)]);
        let doubtful: Vec<bool> = words.iter().map(|word| word.doubtful).collect();
        assert_eq!(doubtful, [false, false, true, true], "one has no entry, and one is too short");
    }

    #[test]
    fn another_text_than_the_recording_is_not_timed() {
        let parts = found(&[(0.5, 0.6, "one"), (0.6, 0.9, "two")]);
        assert_eq!(timed(&script("one three"), &parts), Err("three".to_owned()));
        assert_eq!(timed(&script("one two three"), &parts), Err("three".to_owned()));
    }

    #[test]
    fn a_cut_on_a_word_is_named_with_the_nearest_pause() {
        let found = broken(&said(), &[0.2, 0.68, 0.9, 1.2, 1.7]);
        let cuts: Vec<(f32, &str, f32)> = found.iter().map(|one| (one.cut, one.word.as_str(), one.free)).collect();
        assert_eq!(cuts, [(0.9, "move", 1.0), (1.7, "Zorblax's", 1.4)]);
    }
}
