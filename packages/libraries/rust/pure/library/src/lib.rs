//! A movie's library: who and what a movie shows, each described and pictured once.
//!
//! [`dress()`] gives a scene what the movie says about it. [`faults()`] finds what does not fit together. [`wants()`] works out
//! from the scenes which pictures are still missing, with the most useful one first. [`browse()`] puts all of it together for a page.

mod browse;
mod dress;
mod faults;
mod wants;

pub use browse::{Browsed, Item, Place, Way, browse, references};
pub use dress::{dress, order, setting, style};
pub use faults::{Fault, Rule, faults};
pub use wants::{Name, Want, wants};

use underpaint_schema::{Entry, Movie, Reference, Version};

/// What `is` names: an entry, and one of its versions.
pub fn find<'a>(movie: &'a Movie, is: &str) -> Option<(&'a Entry, Option<&'a Version>)> {
    let (id, version) = is.split_once('/').map_or((is, None), |(id, version)| (id, Some(version)));
    let entry = movie.library.iter().find(|entry| entry.id == id)?;
    match version {
        None => Some((entry, None)),
        Some(version) => Some((entry, Some(entry.versions.get(version)?))),
    }
}

/// The pictures of a version, and then those that hold for every version.
pub fn pictures<'a>(entry: &'a Entry, version: Option<&'a Version>) -> impl Iterator<Item = &'a Reference> {
    version.into_iter().flat_map(|version| &version.pictures).chain(&entry.pictures)
}
