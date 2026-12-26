//! Folders of recordings on this computer. The name of a file and what is written inside it say what is heard.

use serde::{Deserialize, Serialize};

use crate::find::{Found, plain};
use crate::licence::Licence;

/// The kinds of file that hold sound.
pub const KINDS: [&str; 8] = ["wav", "mp3", "ogg", "flac", "aif", "aiff", "m4a", "opus"];
/// So many bytes from the start of a file say enough of it.
pub const HEAD: usize = 64 * 1024;

/// A folder that somebody showed us once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shelf {
    pub folder: String,
    pub licence: Licence,
    pub author: String,
}

/// What a WAV file says of itself.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Said {
    pub seconds: Option<f32>,
    /// What the recordist wrote.
    pub about: String,
}

fn number(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// Reads the start of a WAV file. Its parts can stand in any order.
pub fn wav(head: &[u8]) -> Said {
    let mut said = Said::default();
    if head.get(..4) != Some(b"RIFF") || head.get(8..12) != Some(b"WAVE") {
        return said;
    }
    let (mut at, mut rate) = (12, None);
    while let (Some(name), Some(size)) = (head.get(at..at + 4), number(head, at + 4)) {
        match name {
            // Bytes in a second.
            b"fmt " => rate = number(head, at + 16),
            // The first 256 bytes of this part are the description.
            b"bext" => {
                let text = head.get(at + 8..(at + 264).min(head.len())).unwrap_or_default();
                let text = text.split(|byte| *byte == 0).next().unwrap_or_default();
                said.about = plain(&String::from_utf8_lossy(text));
            }
            b"data" => {
                #[expect(clippy::cast_precision_loss, reason = "a length in seconds needs no more")]
                let long = rate.filter(|rate| *rate > 0).map(|rate| size as f32 / rate as f32);
                said.seconds = long;
            }
            _ => {}
        }
        // Parts begin at even places.
        let Some(next) = usize::try_from(size).ok().and_then(|size| at.checked_add(8 + size + size % 2)) else { break };
        at = next;
    }
    said
}

/// A file of a shelf. `inside` is its path from the folder, with `/` on every system.
pub fn found(shelf: &Shelf, inside: &str, file: &str, said: &Said) -> Found {
    let (path, name) = inside.rsplit_once('/').unwrap_or(("", inside));
    let title = name.rsplit_once('.').map_or(name, |(name, _)| name).replace('_', " ");
    Found {
        id: format!("shelf:{inside}"),
        title: plain(&title),
        author: shelf.author.clone(),
        source: "your shelf".to_owned(),
        page: String::new(),
        file: file.to_owned(),
        licence: shelf.licence.clone(),
        credit: None,
        seconds: said.seconds,
        words: plain(&format!("{} {}", said.about, path.replace(['_', '/'], " "))),
        preview: false,
    }
}

#[cfg(test)]
mod tests {
    use super::{Said, Shelf, found, wav};
    use crate::find::Query;
    use crate::licence::Licence;

    fn part(name: [u8; 4], held: &[u8]) -> Vec<u8> {
        let size = u32::try_from(held.len()).unwrap().to_le_bytes();
        [&name[..], &size, held].concat()
    }

    #[test]
    fn a_recording_says_how_long_it_is_and_what_it_holds() {
        let mut about = b"Heavy oak door, slow creak\0left over".to_vec();
        about.resize(602, 0);
        let mut shape = vec![1, 0, 2, 0];
        shape.extend(48_000_u32.to_le_bytes());
        shape.extend(192_000_u32.to_le_bytes());
        shape.extend([4, 0, 16, 0]);
        let mut file = [b"RIFF\0\0\0\0WAVE".to_vec(), part(*b"bext", &about), part(*b"fmt ", &shape)].concat();
        // The sound itself is not in the head of the file.
        file.extend([b"data".as_slice(), &384_000_u32.to_le_bytes()].concat());
        let said = wav(&file);
        assert_eq!((said.seconds, said.about.as_str()), (Some(2.0), "Heavy oak door, slow creak"));
        assert_eq!(wav(b"ID3 something else"), Said::default());
        assert_eq!(wav(b"RIFF\0\0\0\0WAVEdata"), Said::default());
    }

    #[test]
    fn folders_say_what_is_heard_too() {
        let licence = Licence::said("sonniss").unwrap();
        let shelf = Shelf { folder: "/sounds".to_owned(), licence, author: "Sonniss".to_owned() };
        let one = found(&shelf, "Old_Doors/DOOR_Creak_01.wav", "/sounds/Old_Doors/DOOR_Creak_01.wav", &Said::default());
        assert_eq!((one.title.as_str(), one.words.as_str()), ("DOOR Creak 01", "Old Doors"));
        let query = Query { words: "old door creaking".to_owned(), ..Query::default() };
        assert!(one.fits(&query) > 0.8);
    }
}
