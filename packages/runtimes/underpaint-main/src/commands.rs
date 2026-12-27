//! What a page can ask the app to do. `underpaint_bridge` says what each ask is. There is one command for each kind of page,
//! and `capabilities` says which window may call which.

#![expect(clippy::needless_pass_by_value, reason = "Tauri hands every argument over")]

use std::env;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use tauri::{AppHandle, Manager as _, WebviewWindow};
use tauri_plugin_clipboard_manager::ClipboardExt as _;
use underpaint_bridge::{About, DeskAsk, HomeAnswer, HomeAsk, OpeningAnswer, OpeningAsk, PageAsk};

use crate::parts::Parts;
use crate::pulse::Pulses;
use crate::recent::Shelf;
use crate::update::{self, Offer};
use crate::{Fault, ask, menu, note, windows};

type Answer<What> = Result<What, String>;

/// Answers a page, whatever happens. Without this a fault of ours would leave the page waiting for ever.
fn answer<What>(work: impl FnOnce() -> Result<What, Fault>) -> Answer<What> {
    match catch_unwind(AssertUnwindSafe(work)) {
        Ok(done) => done.map_err(|error| error.to_string()),
        Err(_) => Err("Underpaint made a mistake here. Try it again.".to_owned()),
    }
}

/// Any page, about itself.
#[tauri::command(async)]
pub(crate) fn page(window: WebviewWindow, ask: PageAsk) -> Answer<()> {
    answer(|| {
        let app = window.app_handle();
        match ask {
            PageAsk::Up => window.state::<Pulses>().up(window.label()),
            PageAsk::Broke { words } => {
                note(&format!("the page of {} broke: {words}", window.label()));
                window.state::<Pulses>().up(window.label());
                update::rescue(app);
            }
            PageAsk::Again => windows::again(&window)?,
            PageAsk::Update => update::look(app),
        }
        Ok(())
    })
}

/// The first window.
#[tauri::command(async)]
pub(crate) fn home(app: AppHandle, ask: HomeAsk) -> Answer<HomeAnswer> {
    answer(|| {
        match ask {
            HomeAsk::About => return Ok(HomeAnswer::About { about: about(&app) }),
            HomeAsk::Open { folder } => ask::open(&app, folder),
            HomeAsk::Pick => ask::pick(&app),
            HomeAsk::Create => ask::create(&app),
            HomeAsk::Example => ask::example(&app),
            HomeAsk::Forget { folder } => {
                app.state::<Shelf>().forget(&folder)?;
                menu::refresh(&app)?;
            }
            HomeAsk::CopyWords => copy_words(&app)?,
            HomeAsk::Install => update::install(&app),
        }
        Ok(HomeAnswer::Done)
    })
}

/// A window whose movie is on its way.
#[tauri::command(async)]
pub(crate) fn opening(window: WebviewWindow, ask: OpeningAsk) -> Answer<OpeningAnswer> {
    answer(|| match ask {
        OpeningAsk::Begin { trusted } => windows::begin(&window, trusted),
        OpeningAsk::Leave => windows::leave(&window).map(|()| OpeningAnswer::Done),
    })
}

/// The desk of a movie. Its page comes from the command, so it can do the least.
#[tauri::command(async)]
pub(crate) fn desk(window: WebviewWindow, ask: DeskAsk) -> Answer<()> {
    answer(|| match ask {
        DeskAsk::Wear { theme } => {
            window.state::<Shelf>().wear(theme)?;
            Ok(window.set_theme(Some(windows::native(theme)))?)
        }
    })
}

fn about(app: &AppHandle) -> About {
    About {
        version: app.package_info().version.to_string(),
        movies: app.state::<Shelf>().movies(),
        update: app.state::<Offer>().version(),
    }
}

/// Puts the words for an agent on the clipboard.
fn copy_words(app: &AppHandle) -> Result<(), Fault> {
    // An AppImage lies in a folder that is gone once the app is closed.
    let lasts = env::var_os("APPIMAGE").is_none();
    let words = for_agent(lasts.then_some(app.state::<Parts>().command.as_path()));
    Ok(app.clipboard().write_text(words)?)
}

fn for_agent(command: Option<&Path>) -> String {
    let command = command.map_or_else(
        || "Install the `underpaint` command from https://github.com/Braden1996/underpaint/releases.".to_owned(),
        |command| format!("The command is at \"{}\". Run it by that path.", command.display()),
    );
    format!(
        "Plan this film with Underpaint, a compiler for shots. You write scenes, it checks them, and I watch.\n\n\
         {command}\n\n\
         First read https://raw.githubusercontent.com/Braden1996/underpaint/main/README.agents.md. It has the format and \
         the working loop. Start with underpaint init film and underpaint sdk. Run underpaint suggest film/scene.ts --json \
         while writing. Treat creative advice as optional. Run underpaint next film --json for production. \
         Keep all scenes of the film in one folder, and tell me its path as soon as the first scene is \
         there: I open it in the Underpaint app, which follows every change. Ask me before you pay for any video."
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{answer, for_agent};

    #[test]
    fn an_agent_is_told_where_the_command_is() {
        assert!(for_agent(Some(Path::new("/Apps/My Apps/underpaint"))).contains("at \"/Apps/My Apps/underpaint\""));
        assert!(for_agent(None).contains("releases"));
    }

    #[test]
    fn a_page_is_answered_even_when_the_app_is_wrong() {
        assert_eq!(answer(|| Ok(1)), Ok(1));
        assert_eq!(answer::<()>(|| Err("no".into())), Err("no".to_owned()));
        assert!(answer::<()>(|| panic!("a fault")).unwrap_err().contains("mistake"));
    }
}
