//! Every place that gives sounds, how to ask it, and how to read its answer.
//!
//! A source gets its own module, which knows its addresses and its form of answer, and nobody else does.

pub mod commons;
pub mod incompetech;
pub mod openverse;
pub mod shelf;

use crate::find::Kind;

/// A place that gives sounds without an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Folders on this computer.
    Shelf,
    Incompetech,
    Commons,
    Openverse,
}

impl Source {
    /// The ones that are fastest and ask nobody come first.
    pub const ALL: [Self; 4] = [Self::Shelf, Self::Incompetech, Self::Commons, Self::Openverse];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Shelf => "shelf",
            Self::Incompetech => "incompetech",
            Self::Commons => "commons",
            Self::Openverse => "openverse",
        }
    }

    pub const fn about(self) -> &'static str {
        match self {
            Self::Shelf => {
                "folders on this computer, such as the bundles that Sonniss gives away. No limit, and the whole recordings"
            }
            Self::Incompetech => {
                "about 1400 pieces of music by Kevin MacLeod, with mood, tempo and instruments. CC BY 4.0"
            }
            Self::Commons => {
                "Wikimedia Commons: classical music, nature, history. Much of it is spoken words. After a few files it gives none for ten minutes"
            }
            Self::Openverse => {
                "Freesound's effects, by the search of Openverse. 10 searches a day without an account, 20 sounds each, \
                 and smaller copies than on Freesound itself"
            }
        }
    }

    /// Whether it is worth asking for this.
    pub const fn has(self, kind: Kind) -> bool {
        match self {
            Self::Shelf | Self::Commons => true,
            Self::Incompetech => matches!(kind, Kind::Music),
            // Its music is from a service whose terms allow no copies that are kept.
            Self::Openverse => matches!(kind, Kind::Effect),
        }
    }

    /// The only computers from which a file of this source may come.
    pub fn keeps(self, host: &str) -> bool {
        match self {
            Self::Shelf => false,
            Self::Incompetech => host == "incompetech.com",
            Self::Commons => host == "upload.wikimedia.org",
            Self::Openverse => host == "freesound.org" || host.ends_with(".freesound.org"),
        }
    }

    /// The source of a sound, from its id.
    pub fn of(id: &str) -> Option<Self> {
        let (name, _) = id.split_once(':')?;
        Self::ALL.into_iter().find(|source| source.name() == name)
    }
}

/// Words as they stand in an address.
fn encoded(text: &str) -> String {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte);
    text.bytes().map(|byte| if plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") }).collect()
}

#[cfg(test)]
mod tests {
    use super::{Source, encoded};

    #[test]
    fn an_id_says_its_source_and_a_file_comes_only_from_there() {
        assert_eq!(Source::of("openverse:abc"), Some(Source::Openverse));
        assert_eq!((Source::of("elsewhere:abc"), Source::of("abc")), (None, None));
        assert!(Source::Openverse.keeps("cdn.freesound.org") && !Source::Openverse.keeps("evilfreesound.org"));
        assert_eq!(encoded("big door & co"), "big%20door%20%26%20co");
    }
}
