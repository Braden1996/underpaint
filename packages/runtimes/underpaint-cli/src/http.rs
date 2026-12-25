//! Answers for a browser, and what it asks for.

use std::io;

use serde::Serialize;
use tiny_http::{Header, Request, Response, StatusCode};

use crate::Fault;

pub(crate) type Answer = Response<Box<dyn io::Read + Send>>;

/// The first and the last byte of "bytes=100-", when they are in the file.
pub(crate) fn part(range: &str, length: u64) -> Option<(u64, u64)> {
    let (from, to) = range.strip_prefix("bytes=")?.split_once('-')?;
    let last = length.checked_sub(1)?;
    let (from, to) = if from.is_empty() {
        (length.saturating_sub(to.parse().ok()?), last)
    } else {
        (from.parse().ok()?, to.parse().map_or(last, |to: u64| to.min(last)))
    };
    (from <= to).then_some((from, to))
}

pub(crate) fn header(request: &Request, name: &'static str) -> Option<String> {
    request.headers().iter().find(|one| one.field.equiv(name)).map(|one| one.value.as_str().to_owned())
}

pub(crate) fn field(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).unwrap_or_else(|()| unreachable!("every header here is plain ASCII"))
}

pub(crate) fn bytes(body: Vec<u8>, kind: &str) -> Answer {
    let size = body.len();
    // Everything here can change while the page is open, and WebKit keeps a script that it was only told to look at again.
    let head = vec![field("Content-Type", kind), field("Cache-Control", "no-store")];
    Response::new(StatusCode(200), head, Box::new(io::Cursor::new(body)), Some(size), None)
}

pub(crate) fn words(status: u16, text: &str) -> Answer {
    bytes(text.as_bytes().to_vec(), "text/plain; charset=utf-8").with_status_code(status)
}

pub(crate) fn json(value: &impl Serialize) -> Result<Answer, Fault> {
    Ok(bytes(serde_json::to_vec(value)?, "application/json"))
}

/// Everything but letters, numbers and a few signs as `%2F`.
pub(crate) fn encoded(text: &str) -> String {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
    text.bytes().map(|byte| if plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") }).collect()
}

pub(crate) fn decoded(text: &str) -> String {
    let mut found = Vec::new();
    let mut rest = text.as_bytes();
    while let [byte, after @ ..] = rest {
        let code = after.get(..2).and_then(|two| u8::from_str_radix(std::str::from_utf8(two).ok()?, 16).ok());
        if let Some(code) = code.filter(|_| *byte == b'%') {
            found.push(code);
            rest = &after[2..];
        } else {
            found.push(*byte);
            rest = after;
        }
    }
    String::from_utf8_lossy(&found).into_owned()
}

#[cfg(test)]
mod tests {
    use super::{decoded, encoded, part};

    #[test]
    fn a_name_comes_back_as_it_was() {
        for name in ["takes/the letter 2.mp4", "é%2F&=?.png"] {
            assert_eq!(decoded(&encoded(name)), name);
        }
    }

    #[test]
    fn a_film_is_sent_in_the_part_that_was_asked_for() {
        assert_eq!(part("bytes=0-", 100), Some((0, 99)));
        assert_eq!(part("bytes=20-500", 100), Some((20, 99)));
        assert_eq!(part("bytes=-10", 100), Some((90, 99)));
        assert_eq!(part("bytes=100-", 100), None);
        assert_eq!(part("lines=1-2", 100), None);
    }
}
