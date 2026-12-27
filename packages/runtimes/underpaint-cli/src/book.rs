//! What a folder says about its movie, in `movie.ts` or `movie.json`.

use std::fs;
use std::path::Path;

use block_in_schema::Movie;

use crate::{Fault, chosen, script};

/// The files that can hold it. Nobody has to write one.
pub(crate) const FILES: [&str; 5] = ["movie.ts", "movie.mts", "movie.js", "movie.mjs", "movie.json"];

/// Whether a file of this name speaks for the movie, and is no scene.
pub(crate) fn is_book(name: &str) -> bool {
    FILES.contains(&name)
}

/// What the folder says about its movie, with what was chosen in the desk for all of it.
pub(crate) fn read(folder: &Path) -> Result<Movie, Fault> {
    let mut movie = written(folder)?;
    chosen::film(folder, &mut movie)?;
    Ok(movie)
}

/// A folder without such a file says nothing.
fn written(folder: &Path) -> Result<Movie, Fault> {
    let there: Vec<&str> = FILES.into_iter().filter(|file| folder.join(file).is_file()).collect();
    let file = match there.as_slice() {
        [] => return Ok(Movie::default()),
        [file] => *file,
        [one, other, ..] => return Err(format!("{one} and {other} both speak for the movie: keep one of them").into()),
    };
    let path = folder.join(file);
    let bytes = if script::is_script(file) { script::run(&path.display().to_string())? } else { fs::read(&path)? };
    serde_json::from_slice(&bytes).map_err(|error| format!("{file}: {error}").into())
}
