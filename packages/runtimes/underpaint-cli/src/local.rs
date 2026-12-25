//! Free programs that run on this computer: a reader of lines, a finder of people. Each is fetched once, into the cache folder
//! of this user, and nothing that it is given leaves the computer.

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::{env, fs};

use crate::Fault;

/// A script of ours with the one package that it needs.
pub(crate) struct Local {
    /// What a person would call it: "the reader".
    pub name: &'static str,
    /// What it is for: "spoken lines".
    pub work: &'static str,
    pub file: &'static str,
    pub script: &'static str,
    pub package: &'static str,
    pub version: &'static str,
}

impl Local {
    /// Starts the script in its folder, gives it something to read, and waits for its answer. The first time, it is fetched.
    pub(crate) fn run(&self, home: &Path, input: &[u8]) -> Result<Output, Fault> {
        self.prepare(home)?;
        let mut child = [["node", "--no-warnings"], ["bun", "run"]]
            .into_iter()
            .find_map(|[program, option]| {
                let mut command = Command::new(program);
                command.args([option, self.file]).current_dir(home);
                // Bun asks for a proxy by itself, and Node only when it is told to.
                command.env("NODE_USE_ENV_PROXY", "1");
                command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().ok()
            })
            .ok_or_else(|| format!("{} need Node 22.18 or later, or Bun", self.work))?;
        if let Some(mut pipe) = child.stdin.take() {
            // A program that ended early says why itself.
            drop(pipe.write_all(input));
        }
        Ok(child.wait_with_output()?)
    }

    /// Puts the script into the folder, with what it needs.
    fn prepare(&self, home: &Path) -> Result<(), Fault> {
        fs::create_dir_all(home)?;
        fs::write(home.join(self.file), self.script)?;
        let needs = format!(
            "{{ \"private\": true, \"type\": \"module\", \"dependencies\": {{ \"{}\": \"{}\" }} }}\n",
            self.package, self.version
        );
        let known = fs::read_to_string(home.join("package.json")).is_ok_and(|text| text == needs);
        if known && home.join("node_modules").join(self.package).is_dir() {
            return Ok(());
        }
        fs::write(home.join("package.json"), needs)?;
        let run = |program: &str| Command::new(program).arg("install").current_dir(home).output();
        let done = run("bun").or_else(|_error| run("npm"));
        let done =
            done.map_err(|error| format!("{} need Bun or npm once, to fetch {}: {error}", self.work, self.name))?;
        if done.status.success() {
            return Ok(());
        }
        // The next run has to try again.
        drop::<io::Result<()>>(fs::remove_file(home.join("package.json")));
        Err(format!("{} could not be fetched: {}", self.name, reason(&done.stderr)).into())
    }
}

/// A folder of ours in the cache of this user, or the one that a variable names.
pub(crate) fn cache(name: &str, variable: &str) -> Result<PathBuf, Fault> {
    if let Some(folder) = env::var_os(variable) {
        return Ok(PathBuf::from(folder));
    }
    let user = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).map(PathBuf::from);
    let user = user.ok_or_else(|| format!("this user has no home folder. Name one in {variable}"))?;
    let cache = env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
    let usual = if cfg!(target_os = "macos") { "Library/Caches" } else { ".cache" };
    Ok(cache.unwrap_or_else(|| user.join(usual)).join("underpaint").join(name))
}

/// The first line of a report that names a fault.
pub(crate) fn reason(said: &[u8]) -> String {
    let said = String::from_utf8_lossy(said);
    // A program may print a page of its own packed code first, in one line.
    let mut lines = said.lines().map(str::trim).filter(|line| !line.is_empty() && line.len() < 400);
    let first = lines.clone().find(|line| line.to_lowercase().contains("error"));
    first.or_else(|| lines.next()).unwrap_or("it gave no reason").to_owned()
}

#[cfg(test)]
mod tests {
    use super::reason;

    #[test]
    fn a_fault_is_told_in_one_line() {
        assert_eq!(reason(b"at run.js\n\n  Error: no network\n at x"), "Error: no network");
        assert_eq!(reason(b""), "it gave no reason");
    }
}
