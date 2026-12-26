//! What we keep between two commands: answers, files and what was measured. All but the list of shelves can be thrown away.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use std::{env, fs};

use serde::Serialize;
use serde::de::DeserializeOwned;
use underpaint_sounds::Found;
use underpaint_sounds::sources::shelf::Shelf;

use crate::Fault;
use crate::local::cache;
use crate::print::{hash, when};

const FOLDER: &str = "UNDERPAINT_SOUNDS";

#[derive(Debug)]
pub(super) struct Store {
    cache: PathBuf,
    /// The list of shelves. A person made it, so it does not lie in the cache.
    list: PathBuf,
}

impl Store {
    pub(super) fn open() -> Result<Self, Fault> {
        let cache = cache("sounds", FOLDER)?;
        let settings = if env::var_os(FOLDER).is_some() { cache.clone() } else { settings()? };
        Self::at(cache, &settings)
    }

    pub(super) fn at(cache: PathBuf, settings: &Path) -> Result<Self, Fault> {
        for folder in ["answers", "files", "found", "heard", "locks"] {
            fs::create_dir_all(cache.join(folder))?;
        }
        fs::create_dir_all(settings)?;
        Ok(Self { cache, list: settings.join("shelves.json") })
    }

    /// The place for something, by what it is of.
    pub(super) fn place(&self, folder: &str, of: &str, kind: &str) -> PathBuf {
        self.cache.join(folder).join(format!("{}.{kind}", hash(of.as_bytes())))
    }

    /// Holds back everybody else who changes this folder, in this program and in others, until it is dropped.
    pub(super) fn alone(&self, folder: &Path) -> Result<File, Fault> {
        let place = self.place("locks", &fs::canonicalize(folder)?.to_string_lossy(), "lock");
        let lock = File::create(place)?;
        lock.lock()?;
        Ok(lock)
    }

    /// An answer that is not older than this.
    pub(super) fn answer(&self, address: &str, most: Duration) -> Option<Vec<u8>> {
        let file = self.place("answers", address, "json");
        let age = when(&file)?.elapsed().unwrap_or_default();
        if age > most { None } else { fs::read(file).ok() }
    }

    pub(super) fn keep_answer(&self, address: &str, answer: &[u8]) -> Result<(), Fault> {
        write(&self.place("answers", address, "json"), answer)
    }

    pub(super) fn remember(&self, one: &Found) -> Result<(), Fault> {
        write(&self.place("found", &one.id, "json"), &serde_json::to_vec(one)?)
    }

    /// A sound that an earlier search found.
    pub(super) fn found(&self, id: &str) -> Result<Found, Fault> {
        let one: Option<Found> = read(&self.place("found", id, "json"))?;
        // Two ids could have one hash, and a wrong sound with a wrong licence is worse than none.
        let one = one.filter(|one| one.id == id);
        Ok(one.ok_or_else(|| format!("I do not know \"{id}\". Look for it with `underpaint sounds find` first"))?)
    }

    pub(super) fn shelves(&self) -> Result<Vec<Shelf>, Fault> {
        Ok(read(&self.list)?.unwrap_or_default())
    }

    pub(super) fn keep_shelves(&self, shelves: &[Shelf]) -> Result<(), Fault> {
        write(&self.list, &pretty(shelves)?)
    }
}

/// Where this user's programs keep what a person set.
fn settings() -> Result<PathBuf, Fault> {
    let user = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).map(PathBuf::from);
    let user = user.ok_or_else(|| format!("this user has no home folder. Name one in {FOLDER}"))?;
    let usual = if cfg!(target_os = "macos") { "Library/Application Support" } else { ".config" };
    let settings = env::var_os("XDG_CONFIG_HOME").map_or_else(|| user.join(usual), PathBuf::from);
    Ok(settings.join("underpaint").join("sounds"))
}

pub(super) fn pretty(what: &(impl Serialize + ?Sized)) -> Result<Vec<u8>, Fault> {
    let mut text = serde_json::to_vec_pretty(what)?;
    text.push(b'\n');
    Ok(text)
}

/// Reads one of our files. One that is not there is nothing, and one that is broken is a fault.
pub(super) fn read<T: DeserializeOwned>(file: &Path) -> Result<Option<T>, Fault> {
    if !file.is_file() {
        return Ok(None);
    }
    serde_json::from_slice(&fs::read(file)?).map(Some).map_err(|error| format!("{}: {error}", file.display()).into())
}

/// A name beside a file for what is not finished. No two writers share one.
pub(super) fn part(file: &Path, kind: &str) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    file.with_extension(format!("{}-{}.part.{kind}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)))
}

/// Writes a whole file or none of it, also while another command reads it.
pub(super) fn write(file: &Path, bytes: &[u8]) -> Result<(), Fault> {
    let part = part(file, "new");
    fs::write(&part, bytes)?;
    fs::rename(&part, file).map_err(|error| format!("{}: {error}", file.display()).into())
}
