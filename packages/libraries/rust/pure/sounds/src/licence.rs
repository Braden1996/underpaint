//! What a film may do with a sound that somebody else made.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What the film is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Use {
    /// Anything, also what earns money. A video with advertisements does.
    #[default]
    Any,
    /// Only for oneself, and never for money.
    Personal,
}

/// The kinds of terms that we know how to judge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Terms {
    PublicDomain,
    Cc0,
    By,
    BySa,
    ByNc,
    ByNcSa,
    ByNd,
    ByNcNd,
    /// The bundles that Sonniss gives away each year.
    Sonniss,
    /// Made by whoever makes the film.
    Own,
    /// Paid for, or allowed by its maker. Its name says how.
    Bought,
}

/// The terms of one sound, with their name and where they are written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Licence {
    pub terms: Terms,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

impl Terms {
    /// From how a source writes it: "by-nc", "cc-by-sa-4.0", "pdm", "cc0". What we do not know has no terms.
    pub fn read(code: &str) -> Option<Self> {
        let code = code.trim().to_lowercase().replace(' ', "-");
        let code = code.strip_prefix("cc-").unwrap_or(&code);
        let kind = code.trim_end_matches(|sign: char| sign.is_ascii_digit() || sign == '.' || sign == '-');
        Some(match kind {
            "cc" | "zero" if code.starts_with("cc0") || code.starts_with("zero") => Self::Cc0,
            "pd" | "pdm" | "mark" | "public-domain" => Self::PublicDomain,
            "by" => Self::By,
            "by-sa" => Self::BySa,
            "by-nc" => Self::ByNc,
            "by-nc-sa" => Self::ByNcSa,
            "by-nd" => Self::ByNd,
            "by-nc-nd" => Self::ByNcNd,
            "sonniss" => Self::Sonniss,
            "mine" | "own" => Self::Own,
            _ => return None,
        })
    }

    /// Whether the film has to name the maker.
    pub const fn wants_credit(self) -> bool {
        matches!(self, Self::By | Self::BySa | Self::ByNc | Self::ByNcSa | Self::ByNd | Self::ByNcNd)
    }

    /// Why a film of this use may not have it. Nothing means that it may.
    pub const fn forbids(self, film: Use) -> Option<&'static str> {
        match self {
            Self::PublicDomain | Self::Cc0 | Self::By | Self::Sonniss | Self::Own | Self::Bought => None,
            Self::BySa | Self::ByNcSa => Some("it can bind the whole film to the same licence"),
            Self::ByNd | Self::ByNcNd => Some("it may not be changed, and laying a sound under pictures changes it"),
            Self::ByNc => match film {
                Use::Any => Some("it is not for a film that earns money"),
                Use::Personal => None,
            },
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::PublicDomain => "Public domain",
            Self::Cc0 => "CC0",
            Self::By => "CC BY",
            Self::BySa => "CC BY-SA",
            Self::ByNc => "CC BY-NC",
            Self::ByNcSa => "CC BY-NC-SA",
            Self::ByNd => "CC BY-ND",
            Self::ByNcNd => "CC BY-NC-ND",
            Self::Sonniss => "Sonniss GameAudioGDC licence",
            Self::Own => "Own recording",
            Self::Bought => "Bought",
        }
    }
}

impl Licence {
    /// Terms with a version, such as "4.0", and the page that holds them.
    pub fn new(terms: Terms, version: Option<&str>, link: Option<&str>) -> Self {
        let version = version.filter(|version| !version.is_empty() && terms.wants_credit());
        let name = version.map_or_else(|| terms.name().to_owned(), |version| format!("{} {version}", terms.name()));
        Self { terms, name, link: link.filter(|link| link.starts_with("http")).map(str::to_owned) }
    }

    /// What a person says about a file of their own: "mine", "sonniss", "cc0", "by 4.0", or how it was bought.
    pub fn said(words: &str) -> Option<Self> {
        let words = words.trim();
        if words.is_empty() {
            return None;
        }
        // A licence of Creative Commons in words that we cannot read may forbid the film. It is no name of a shop.
        let low = words.to_lowercase();
        let common = low.contains("creative commons") || low.split([' ', '-']).any(|word| word == "cc");
        if common && Terms::read(words).is_none() {
            return None;
        }
        let version = words.rsplit([' ', '-']).next().filter(|end| end.starts_with(|sign: char| sign.is_ascii_digit()));
        Some(Terms::read(words).map_or_else(
            || Self { terms: Terms::Bought, name: words.to_owned(), link: None },
            |terms| Self::new(terms, version, None),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Licence, Terms, Use};

    #[test]
    fn every_way_to_write_a_licence_is_understood() {
        let read = |codes: &[&str]| codes.iter().map(|code| Terms::read(code)).collect::<Vec<_>>();
        assert_eq!(read(&["by", "cc-by-4.0", "CC BY 3.0"]), [Some(Terms::By); 3]);
        assert_eq!(read(&["cc0", "cc-zero", "CC0 1.0"]), [Some(Terms::Cc0); 3]);
        assert_eq!(read(&["pd", "pdm", "Public domain"]), [Some(Terms::PublicDomain); 3]);
        assert_eq!(
            read(&["cc-by-sa-4.0", "by-nc", "by-nc-nd"]),
            [Some(Terms::BySa), Some(Terms::ByNc), Some(Terms::ByNcNd)]
        );
        // What nobody knows is never taken for something free.
        assert_eq!(read(&["sampling+", "gfdl", "", "fair use"]), [None; 4]);
    }

    #[test]
    fn a_film_that_earns_money_gets_less() {
        assert!(Terms::ByNc.forbids(Use::Any).is_some() && Terms::ByNc.forbids(Use::Personal).is_none());
        for terms in [Terms::ByNd, Terms::ByNcNd, Terms::BySa, Terms::ByNcSa] {
            assert!(terms.forbids(Use::Personal).is_some(), "{terms:?}");
        }
        assert!(Terms::By.forbids(Use::Any).is_none() && Terms::By.wants_credit());
    }

    #[test]
    fn a_person_can_say_where_a_file_is_from() {
        let said = |words| Licence::said(words).unwrap();
        assert_eq!((said("mine").terms, said("sonniss").terms), (Terms::Own, Terms::Sonniss));
        assert_eq!(said("CC BY 4.0").name, "CC BY 4.0");
        let bought = said("Epidemic Sound, one video");
        assert_eq!((bought.terms, bought.name.as_str()), (Terms::Bought, "Epidemic Sound, one video"));
        for unclear in ["  ", "Creative Commons Attribution-NonCommercial", "CC sampling+"] {
            assert!(Licence::said(unclear).is_none(), "{unclear}");
        }
    }
}
