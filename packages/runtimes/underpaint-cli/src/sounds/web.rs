//! Asks the sources, no more often than it must, and fetches files only from where a source keeps them.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use std::{fs, thread};

use underpaint_sounds::Found;
use underpaint_sounds::sources::Source;
use underpaint_sounds::sources::shelf::KINDS;
use ureq::Agent;
use ureq::http::{Response, StatusCode, Uri};
use ureq::tls::{RootCerts, TlsConfig};

use super::store::{Store, write};
use crate::Fault;

const DAY: Duration = Duration::from_hours(24);
/// Answers of a search change slowly, and some sources allow few of them.
const MONTH: Duration = Duration::from_hours(24 * 30);
/// Bytes of an answer, and of a file.
const ANSWER: u64 = 32 * 1024 * 1024;
const FILE: u64 = 512 * 1024 * 1024;
/// What most sources are told.
const NAME: &str = "sound-library/1.0";
/// Wikimedia wants every program to say what it is and where somebody can ask about it, and slows down those that do not.
const OPEN: &str = concat!("underpaint/", env!("CARGO_PKG_VERSION"), " (https://underpaint.xyz)");
/// How often a busy source is asked, and the pause between.
const TRIES: usize = 2;
const PAUSE: Duration = Duration::from_secs(2);
/// The longest wait before a file, in seconds, that nobody has to be told about.
const SHORT: u64 = 15;

#[expect(deprecated, reason = "the other one is built with a C compiler, and the desktop app has this one already")]
/// A browser of ours. It trusts whom the system trusts, and names neither the film nor anybody who makes it.
fn agent(name: &str) -> Agent {
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    let set = Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .user_agent(name)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_global(Some(Duration::from_mins(5)))
        .http_status_as_error(false);
    set.build().into()
}

fn body(mut answer: Response<ureq::Body>, most: u64) -> Result<Vec<u8>, Fault> {
    match answer.status() {
        StatusCode::TOO_MANY_REQUESTS => Err("it is asked too often just now. Try again in a minute".into()),
        status if status.is_success() => Ok(answer.body_mut().with_config().limit(most).read_to_vec()?),
        status => Err(format!("it answered with {status}").into()),
    }
}

/// A whole catalogue, fetched once a day. An old one is better than none.
pub(super) fn catalogue(store: &Store, address: &str) -> Result<Vec<u8>, Fault> {
    if let Some(known) = store.answer(address, DAY) {
        return Ok(known);
    }
    match agent(NAME).get(address).call().map_err(Fault::from).and_then(|answer| body(answer, ANSWER)) {
        Ok(new) => {
            store.keep_answer(address, &new)?;
            Ok(new)
        }
        Err(error) => store.answer(address, Duration::MAX).ok_or(error),
    }
}

/// A search that costs one of a few. `left` is the header that counts them.
pub(super) fn search(store: &Store, address: &str, left: &str) -> Result<(Vec<u8>, Option<String>), Fault> {
    if let Some(known) = store.answer(address, MONTH) {
        return Ok((known, None));
    }
    let answer = agent(NAME).get(address).call()?;
    if answer.status() == StatusCode::TOO_MANY_REQUESTS {
        return Err("no more new searches today without an account. Words that were searched before still work".into());
    }
    let left = answer.headers().get(left).and_then(|left| left.to_str().ok()).map(str::to_owned);
    let answer = body(answer, ANSWER)?;
    store.keep_answer(address, &answer)?;
    Ok((answer, left))
}

/// A search at a source that is often too busy, and says so in an answer that looks good.
pub(super) fn patient(
    store: &Store,
    address: &str,
    read: fn(&[u8]) -> Result<Vec<Found>, String>,
) -> Result<Vec<Found>, Fault> {
    if let Some(known) = store.answer(address, MONTH) {
        return Ok(read(&known)?);
    }
    let agent = agent(OPEN);
    let mut said = String::new();
    for each in 0..TRIES {
        if each > 0 {
            thread::sleep(PAUSE);
        }
        let answer = body(agent.get(address).call()?, ANSWER)?;
        match read(&answer) {
            Ok(found) => {
                store.keep_answer(address, &answer)?;
                return Ok(found);
            }
            Err(error) => said = error,
        }
    }
    Err(said.into())
}

/// The file of a sound on this computer. It is fetched once.
pub(super) fn file(store: &Store, one: &Found) -> Result<PathBuf, Fault> {
    let source = Source::of(&one.id).ok_or("its id names no source")?;
    if source == Source::Shelf {
        let file = PathBuf::from(&one.file);
        return if file.is_file() { Ok(file) } else { Err(format!("{} is not there any more", one.file).into()) };
    }
    let kind = kind(&one.file);
    let place = store.place("files", &one.id, kind);
    if place.is_file() {
        return Ok(place);
    }
    allowed(source, &one.file)?;
    // Wikimedia lets somebody without an account have a few files, and then asks for minutes of patience.
    let pause = format!("pause of {}", source.name());
    let asked = store.answer(&pause, Duration::MAX).and_then(|asked| String::from_utf8(asked).ok()?.parse().ok());
    if let Some(asked) = asked.filter(|asked| store.answer(&pause, Duration::from_secs(*asked)).is_some()) {
        return Err(patience(source, asked).into());
    }
    let name = if source == Source::Commons { OPEN } else { NAME };
    let fetch = || agent(name).get(&one.file).config().max_redirects(0).build().call();
    let mut answer = fetch()?;
    if let Some(asked) = wait(&answer).filter(|asked| *asked <= SHORT) {
        thread::sleep(Duration::from_secs(asked + 1));
        answer = fetch()?;
    }
    if let Some(asked) = wait(&answer) {
        store.keep_answer(&pause, asked.to_string().as_bytes())?;
        return Err(patience(source, asked).into());
    }
    let bytes = body(answer, FILE)?;
    write(&place, &bytes)?;
    Ok(place)
}

/// The seconds that a server asks us to wait, when it gives nothing before.
fn wait(answer: &Response<ureq::Body>) -> Option<u64> {
    let asked = answer.headers().get("retry-after").and_then(|asked| asked.to_str().ok()?.parse().ok());
    (answer.status() == StatusCode::TOO_MANY_REQUESTS).then(|| asked.unwrap_or(60))
}

fn patience(source: Source, asked: u64) -> String {
    let long = if asked < 60 { format!("{asked} s") } else { format!("{} min", asked.div_ceil(60)) };
    format!("{} gives no more files for up to {long}. Take one from another source, or wait", source.name())
}

/// The kind of a file, from its name. Everything else is fetched as an MP3, and ffmpeg looks for itself.
pub(super) fn kind(file: &str) -> &'static str {
    let end = file.rsplit('.').next().unwrap_or_default().to_lowercase();
    KINDS.into_iter().find(|kind| *kind == end).unwrap_or("mp3")
}

/// Whether an address that a stranger wrote leads to where this source keeps its files.
fn allowed(source: Source, address: &str) -> Result<(), Fault> {
    let uri: Uri = address.parse()?;
    let good = uri.scheme_str() == Some("https") && uri.host().is_some_and(|host| source.keeps(host));
    if good { Ok(()) } else { Err(format!("{address} is not where {} keeps its files", source.name()).into()) }
}

/// Throws away a file that turned out to be no sound.
pub(super) fn forget(store: &Store, one: &Found) {
    if Source::of(&one.id) != Some(Source::Shelf) {
        // When it cannot be removed, the next try says the same as this one.
        drop(fs::remove_file(store.place("files", &one.id, kind(&one.file))));
    }
}

#[cfg(test)]
mod tests {
    use underpaint_sounds::sources::Source;

    use super::{allowed, kind};

    #[test]
    fn a_file_comes_only_from_the_computers_of_its_source() {
        for address in ["https://evil.example/a.mp3", "http://cdn.freesound.org/a.mp3", "file:///etc/passwd", "x y"] {
            assert!(allowed(Source::Openverse, address).is_err(), "{address}");
        }
        allowed(Source::Openverse, "https://cdn.freesound.org/previews/369/a.mp3").unwrap();
        assert_eq!((kind("a/B.WAV"), kind("https://x.org/play?id=1")), ("wav", "mp3"));
    }
}
