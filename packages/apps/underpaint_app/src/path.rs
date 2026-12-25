//! Where the programs of this person are.
//!
//! A scene in TypeScript needs Node or Bun. Somebody who starts the app from the Dock or a menu gives it the short search
//! path of the system, without the folders that their shell adds. So the app asks the shell once.

use std::ffi::OsString;

#[cfg(not(windows))]
pub(crate) fn search() -> Option<OsString> {
    use std::process::{Command, Stdio};
    use std::sync::mpsc;
    use std::time::Duration;
    use std::{env, thread};

    /// A shell that asks something at its start would wait for ever.
    const PATIENCE: Duration = Duration::from_secs(3);

    let shell = env::var_os("SHELL")?;
    let mut command = Command::new(shell);
    command.args(["-ilc", "env"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        // Nobody listens any more when it took too long.
        drop(tell.send(command.output()));
    });
    let done = told.recv_timeout(PATIENCE).ok()?.ok()?;
    joined(found(&String::from_utf8_lossy(&done.stdout))?, &env::var("PATH").unwrap_or_default())
}

/// Windows gives every program the same search path.
#[cfg(windows)]
pub(crate) const fn search() -> Option<OsString> {
    None
}

/// The search path among all that a shell says at its start. The last one counts.
#[cfg(not(windows))]
fn found(said: &str) -> Option<&str> {
    said.lines().filter_map(|line| line.strip_prefix("PATH=")).next_back().filter(|path| !path.is_empty())
}

/// What the shell has first, and then what only the app has.
#[cfg(not(windows))]
fn joined(shell: &str, own: &str) -> Option<OsString> {
    let mut folders = Vec::new();
    for folder in std::env::split_paths(shell).chain(std::env::split_paths(own)) {
        if !folder.as_os_str().is_empty() && !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    std::env::join_paths(folders).ok()
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::{found, joined};

    #[test]
    fn the_path_is_found_among_greetings() {
        assert_eq!(found("Welcome back!\nPATH=/old\nHOME=/me\nPATH=/me/bin:/bin\n"), Some("/me/bin:/bin"));
        assert_eq!(found("PATH=\n"), None);
        assert_eq!(found("no such thing"), None);
    }

    #[test]
    fn the_folders_of_the_shell_come_first_and_once() {
        assert_eq!(joined("/me/bin:/bin", "/bin:/app").unwrap(), "/me/bin:/bin:/app");
    }
}
