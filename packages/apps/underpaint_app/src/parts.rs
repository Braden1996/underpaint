//! What lies beside the app: the command, the desk, the first page and the examples.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager as _};

use crate::{Fault, path};

/// Where `sgt build` puts each part, under the folder that it writes to.
const BUILT: &str = ".sergeant/out";

#[derive(Debug, Clone)]
pub(crate) struct Parts {
    /// The `underpaint` command.
    pub command: PathBuf,
    /// The page of the desk.
    pub desk: PathBuf,
    /// The page of the first window.
    pub home: PathBuf,
    /// A movie to look at before there is one of your own.
    pub examples: PathBuf,
    /// Where programs such as Node are found. An app that was not started from a terminal does not know.
    pub search: Option<OsString>,
}

impl Parts {
    /// In a packed app everything is inside it. In a copy of the repository it is where `sgt build` left it.
    pub(crate) fn find(app: &AppHandle) -> Result<Self, Fault> {
        let program = env::current_exe()?;
        let resources = app.path().resource_dir()?;
        let packed = Self::packed(&program, &resources);
        let mut found = packed.or_else(|| program.ancestors().find_map(Self::built)).ok_or(
            "parts of the app are missing: install it again, or run `sgt build` in the repository of Underpaint",
        )?;
        found.search = path::search();
        Ok(found)
    }

    fn packed(program: &Path, resources: &Path) -> Option<Self> {
        let command = program.with_file_name(format!("underpaint{}", env::consts::EXE_SUFFIX));
        Self::whole(command, resources.join("desk"), resources.join("home"), resources.join("examples"))
    }

    fn built(root: &Path) -> Option<Self> {
        let out = root.join(BUILT);
        let unit = |name: &str| {
            let places = [out.join("apps").join(format!("underpaint_{name}")), out.join("underpaint").join(name)];
            places.into_iter().find(|place| place.is_dir())
        };
        let command = unit("cli")?.join(format!("underpaint_cli{}", env::consts::EXE_SUFFIX));
        Self::whole(command, unit("viewer")?, unit("home")?, root.join("packages/apps/underpaint_app/examples"))
    }

    fn whole(command: PathBuf, desk: PathBuf, home: PathBuf, examples: PathBuf) -> Option<Self> {
        let there = command.is_file()
            && [&desk, &home].iter().all(|page| page.join("index.html").is_file())
            && examples.is_dir();
        there.then_some(Self { command, desk, home, examples, search: None })
    }
}
