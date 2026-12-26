//! The `underpaint` command. Reports go to standard output, as text or as JSON.

mod animatic;
mod beside;
mod book;
mod chosen;
mod closely;
mod desk;
mod facts;
mod fidelity;
mod film;
mod frames;
mod gate;
mod http;
mod impacts;
mod library;
mod local;
mod look;
mod measured;
mod movie;
mod next;
mod open;
mod pack;
mod painting;
mod people;
mod prepare;
mod print;
mod ready;
mod recorded;
mod review;
mod runs;
mod script;
mod shelf;
mod sounds;
mod stretch;
mod takes;
mod tries;
mod uploads;
mod voice;
mod words;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::{self, Write as _};
use std::process::ExitCode;
use std::{env, error, fs, path::Path};

use block_in_draw::Guide;
use block_in_lint::{Finding, Severity, guided, lint};
use block_in_schema::{Movie, Scene, from_json, from_msgpack, to_json, to_msgpack};

use crate::runs::Runs;

const HELP: &str = "\
underpaint init <folder>                      typed helpers and a first scene, in TypeScript
underpaint next <scene or folder> [--json] [--model <video model>]
                                              everything that can be done now, at once, and what of it costs money
underpaint prepare <scene or folder> [--model <video model>] [--image-model <image model>]
                 [--guide <kind>] [--at <second>,...]
                                              every request for a picture or a take, in the order in which they can be
                                              made, and one list of what to upload. Makes only what has changed
underpaint uploaded <scene or folder> <file>=<its name at the service>...
                                              writes that name into every request that needs the file
underpaint agree <scene> <their words>        write down that a person said yes to the plan as it is now
underpaint record <scene> <file> good | bad <their words>
                 [--model <model>] [--credits <price>] [--cause <what caused it>]
                                              write down a picture or a take that was paid for, and what a person said
underpaint tries <scene or folder> [--json]   everything that was paid for, what was said about it, and the sum
underpaint check <scene or folder> [--all | --json]
                                              find what is wrong, and how to fix it
underpaint library <scene or folder> [--json] who and what the camera sees, and which pictures are missing
underpaint fidelity <scene> [--json]          the shape and the blur of everybody in the guide, shot by shot, and why
underpaint look <scene> [--json]              how far light, materials, place and depth are decided, and what to settle first
underpaint facts <scene> [--json]             what every shot shows, in words and numbers
underpaint impacts <scene> [--json]           what hits, slides, tears and breaks, when, where and how hard, and every step
underpaint sheet <scene> <out.png>            three frames of every shot, on one page
underpaint plan <scene> <out.png>             the stage from above, with walks and cameras
underpaint still <scene> <seconds> <out.png>  one frame, by its time in the film
                 [--guide plain | empty | jointed]
underpaint animatic <scene or folder>... <out>
                                              the film for people, with voices, sounds and captions: an .mp4, or frames
underpaint models                             the video and image models: their limits, and what they are known for
underpaint prompt <scene> [--guide <kind>] [--model <video model>]
                                              the words for the video model, and what they had no room for
underpaint plates <scene> <folder>            the empty place from every camera, to paint pictures from
underpaint pack <scene> <folder>              guide film, prompt and request for a video model.
                 [--guide plain | empty | jointed] [--blur <pixels>] [--model <video model>]
                 [--frames <folder of key frames>] [--accept <second>,...] [--after <take before>]
underpaint keys <scene> [--json]              the frames that are worth a picture for the video model, and why
underpaint brief <scene or folder>            the whole movie in words, worked out from its scenes: people, props, every shot
underpaint open <scene or folder>             the desk: play the movie, look round, compare takes. Follows every change
underpaint desk <scene or folder> <to> [<take>...]
                                              the same as files, for a page that needs no server
underpaint ready <scene> <video> <prompt.txt> --frames <folder> | --no-frames
                                              all that you are about to pay for: is it the right film, and are its key frames good?
underpaint frames <scene> <folder>            for each key frame its plan, its pictures and its words, for an image model
                 [--at <second>,...] [--model <image model>] [--plan soft | sharp]
underpaint match <scene> <seconds> <picture> <folder> [--json]
                                              a painted key frame beside its plan: the size and place of everybody in it
underpaint match <scene> <folder of key frames>
                                              all of them together
underpaint review <scene> <video> <folder>    the finished video beside its plan, moment by moment
underpaint words <recording> <script.txt> [--cuts <second>,...] [--json]
                                              when each word is said, and which cuts of the film fall on one
underpaint sounds find <words in quotes> [--music] [--shortest <s>] [--longest <s>] [--movie <folder>]
                                              free sounds and music that the film may use, from every source at once
underpaint sounds hear <id>...                fetches sounds and says what they are like, in numbers and a picture
underpaint sounds take <id>... <movie>        copies them into the movie, and writes down licence and credit
underpaint sounds add <file> <movie> --licence <mine | cc0 | how you got it> [--author <name>]
                                              writes down a sound that you have already
underpaint sounds shelf <folder> --licence <sonniss | ...>
                                              a folder of recordings on this computer, for every search
underpaint sounds credits <movie>             who has to be named, and which sounds the film may not use
underpaint sounds sources                     where sounds come from, and the limits of each
underpaint mcp                                the sounds as tools for an agent. Its program starts this by itself
underpaint convert <from> <to>                turn .json into .msgpack, or back
underpaint schema                             print the JSON Schema of a scene

<scene>@5-10 is the stretch from 5 to 10 seconds of its film, in every command that takes a scene.
";

type Fault = Box<dyn error::Error + Send + Sync>;
type Outcome = Result<ExitCode, Fault>;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = if words == ["mcp"] {
        // The server writes from threads of its own, so nobody else may hold the output.
        sounds::server::serve().map(|()| ExitCode::SUCCESS)
    } else {
        run(&words, &mut io::stdout().lock())
    };
    done.unwrap_or_else(|error| {
        // Nothing is left to report to when standard error is closed.
        drop(writeln!(io::stderr(), "{error}"));
        ExitCode::from(2)
    })
}

fn run(words: &[&str], out: &mut impl io::Write) -> Outcome {
    match words {
        ["check", path] => check(path, Told::Short, out),
        ["check", path, "--all"] => check(path, Told::All, out),
        ["check", path, "--json"] | ["check", "--json", path] => check(path, Told::Json, out),
        ["library", path] | ["library", path, "--json"] | ["library", "--json", path] => {
            library::list(path, words.len() == 3, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["facts", path] | ["facts", path, "--json"] | ["facts", "--json", path] => {
            facts::write(&read(path)?, words.len() == 3, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["fidelity", path] | ["fidelity", path, "--json"] | ["fidelity", "--json", path] => {
            fidelity::write(&read(path)?, words.len() == 3, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["look", path] | ["look", path, "--json"] | ["look", "--json", path] => {
            look::write(&read(path)?, words.len() == 3, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["impacts", path] | ["impacts", path, "--json"] | ["impacts", "--json", path] => {
            impacts::write(&read(path)?, words.len() == 3, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["init", folder] => {
            script::init(folder, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["convert", from, to] => {
            let scene = written(from)?;
            fs::write(to, if packed(to) { to_msgpack(&scene) } else { to_json(&scene) }?)?;
            Ok(ExitCode::SUCCESS)
        }
        ["sheet", path, to] => {
            film::sheet(&read(path)?, to)?;
            Ok(ExitCode::SUCCESS)
        }
        ["plan", path, to] => {
            film::plan(&read(path)?, to)?;
            Ok(ExitCode::SUCCESS)
        }
        ["still", path, seconds, to] | ["still", path, seconds, to, "--guide", _] => {
            let guide = words.get(5).map(|name| guide(name)).transpose()?;
            let scene = read(path)?;
            let scene = if guide.is_some() { guided(&scene) } else { scene };
            fs::write(to, film::still(&scene, seconds.parse()?, guide)?)?;
            Ok(ExitCode::SUCCESS)
        }
        ["animatic", paths @ .., to] if !paths.is_empty() => {
            animatic::animatic(paths, to, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["plates", path, to] => {
            film::plates(&read(path)?, to)?;
            Ok(ExitCode::SUCCESS)
        }
        ["brief", path] => {
            let movie = movie::Movie::open(Path::new(path))?;
            write!(out, "{}", underpaint_desk::brief(&movie.title, &movie.read()?))?;
            Ok(ExitCode::SUCCESS)
        }
        ["open", path, how @ ..] if let Some((app, runs)) = Runs::read(how) => {
            open::open(path, app, runs, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["keys", path] | ["keys", path, "--json"] => {
            facts::keys(&read(path)?, words.len() == 3, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["desk", path, to, takes @ ..] => {
            desk::write(path, to, takes, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["words", recording, script, how @ ..] => {
            let good = words::words(recording, script, words::Options::read(how)?, out)?;
            Ok(ExitCode::from(u8::from(!good)))
        }
        ["sounds", verb @ ..] => {
            let good = sounds::run(verb, out)?;
            Ok(ExitCode::from(u8::from(!good)))
        }
        ["schema"] => {
            writeln!(out, "{}", serde_json::to_string_pretty(&schemars::schema_for!(Scene))?)?;
            Ok(ExitCode::SUCCESS)
        }
        [] if env::var_os("PORT").is_some() => {
            open::develop(&env::var("PORT")?, out)?;
            Ok(ExitCode::SUCCESS)
        }
        [] | ["help" | "--help" | "-h"] => {
            out.write_all(HELP.as_bytes())?;
            Ok(ExitCode::SUCCESS)
        }
        _ => for_models(words, out),
    }
}

/// What goes to a model, and what came back from one.
fn for_models(words: &[&str], out: &mut impl io::Write) -> Outcome {
    match words {
        ["prompt", path, how @ ..] => {
            let how = pack::Options::read(how)?;
            let words = underpaint_pack::write(&guided(&read(path)?), how.guide, &how.model);
            writeln!(out, "{}", words.text)?;
            pack::count(&words, &how.model, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["next", path, how @ ..] => {
            next::tell(path, &next::Options::read(how)?, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["prepare", path, how @ ..] => {
            let good = prepare::prepare(path, &prepare::Options::read(how)?, out)?;
            Ok(ExitCode::from(u8::from(!good)))
        }
        ["uploaded", path, pairs @ ..] => {
            uploads::uploaded(path, pairs, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["record", path, file, verdict @ ("good" | "bad"), said, how @ ..] => {
            tries::record(&read(path)?, path, (file, *verdict == "good", said), tries::Options::read(how)?, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["tries", path] | ["tries", path, "--json"] => {
            tries::tell(path, words.len() == 3, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["agree", path, said] => {
            // `next` asks for a yes to the whole scene.
            let (path, _) = stretch::split(path);
            next::agree(&read(path)?, path, said, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["frames", path, to, how @ ..] => {
            let good = frames::frames(&read(path)?, path, to, &frames::Options::read(how)?, out)?;
            Ok(ExitCode::from(u8::from(!good)))
        }
        ["models"] => {
            frames::models(out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["pack", path, to, how @ ..] => {
            pack::pack(&read(path)?, path, to, &pack::Options::read(how)?, out)?;
            Ok(ExitCode::SUCCESS)
        }
        ["match", path, frames] => {
            let good = measured::all(&read(path)?, frames, out)?;
            Ok(ExitCode::from(u8::from(!good)))
        }
        ["match", path, seconds, picture, to, how @ ..] if matches!(how, [] | ["--json"]) => {
            let good = beside::beside(&read(path)?, seconds.parse()?, picture, to, !how.is_empty(), out)?;
            Ok(ExitCode::from(u8::from(!good)))
        }
        ["review", path, video, to] => {
            let good = review::review(&read(path)?, video, to, out)?;
            Ok(ExitCode::from(u8::from(!good)))
        }
        ["ready", path, video, words, how @ ..] => {
            let scene = read(path)?;
            ready::pictures(&scene, path, how, out)?;
            let good = ready::ready(&scene, video, words, out)?;
            Ok(ExitCode::from(u8::from(!good)))
        }
        _ => Err(format!("I do not know that command.\n\n{HELP}").into()),
    }
}

/// How much of what `check` finds is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Told {
    /// Of many warnings of one kind only the first few, so that they do not bury the others.
    Short,
    All,
    Json,
}

/// Warnings of one rule that are written before the others are only counted.
const FEW: usize = 3;

/// Checks one scene, or a folder as a whole movie.
fn check(path: &str, how: Told, out: &mut impl io::Write) -> Outcome {
    if Path::new(path).is_dir() {
        let good = library::check(path, how, out)?;
        return Ok(ExitCode::from(u8::from(!good)));
    }
    let scene = read(path)?;
    let found = lint(&scene);
    let allowed = if how == Told::Json {
        writeln!(out, "{}", serde_json::to_string_pretty(&found)?)?;
        // The list holds what is wrong with the scene, so this goes where a program does not read it as JSON.
        sounds::check(&scene, path, &mut io::stderr().lock())?
    } else {
        report(&found, how, out)?;
        sounds::check(&scene, path, out)?
    };
    Ok(if allowed { verdict(&found) } else { ExitCode::from(1) })
}

/// How much of the people the guide film shows.
fn guide(name: &str) -> Result<Guide, Fault> {
    match name {
        "plain" => Ok(Guide::Plain),
        "empty" => Ok(Guide::Empty),
        "jointed" => Ok(Guide::Jointed),
        _ => Err(format!("no guide is named \"{name}\": plain, empty or jointed").into()),
    }
}

fn packed(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|extension| extension == "msgpack")
}

/// The scene, with what the movie beside it says about it.
fn read(path: &str) -> Result<Scene, Fault> {
    let (path, stretch) = stretch::split(path);
    let file = Path::new(path);
    let folder = file.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let name = file.file_name().and_then(OsStr::to_str).unwrap_or(path);
    let scene = dressed(path, name, &book::read(folder)?)?;
    Ok(match stretch {
        Some(stretch) => underpaint_pack::part(&scene, stretch),
        None => scene,
    })
}

/// The scene, with what this movie says about the file of this name.
fn dressed(path: &str, name: &str, movie: &Movie) -> Result<Scene, Fault> {
    let mut scene = written(path)?;
    underpaint_library::dress(movie, name, &mut scene);
    chosen::scene(Path::new(path).parent().unwrap_or_else(|| Path::new("")), name, &mut scene)?;
    Ok(scene)
}

/// The scene as it is written.
fn written(path: &str) -> Result<Scene, Fault> {
    let bytes = if script::is_script(path) {
        script::run(path)?
    } else {
        fs::read(path).map_err(|error| format!("{path}: {error}"))?
    };
    let scene = if packed(path) { from_msgpack(&bytes) } else { from_json(&bytes) };
    scene.map_err(|error| format!("{path}: {error}").into())
}

/// 1 when the scene cannot be filmed as written. Warnings alone do not stop a script.
fn verdict(found: &[Finding]) -> ExitCode {
    ExitCode::from(u8::from(found.iter().any(|finding| finding.severity == Severity::Error)))
}

fn report(found: &[Finding], how: Told, out: &mut impl io::Write) -> io::Result<()> {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for finding in found {
        let name = finding.rule.name();
        let count = seen.entry(name).or_default();
        *count += 1;
        if how == Told::Short && finding.severity != Severity::Error && *count > FEW {
            continue;
        }
        let mark = match finding.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Suggestion => "suggest",
        };
        writeln!(out, "{mark:<8}{name:<14} {} at {:.1} s", finding.who, finding.at)?;
        writeln!(out, "        {}", finding.message)?;
        writeln!(out, "        fix: {}\n", finding.fix)?;
    }
    for (name, count) in seen {
        let counted = found.iter().any(|one| one.rule.name() == name && one.severity != Severity::Error);
        if how == Told::Short && counted && count > FEW {
            writeln!(out, "and {} more of {name}. `--all` writes them\n", count - FEW)?;
        }
    }
    let count = |severity| found.iter().filter(|finding| finding.severity == severity).count();
    write!(out, "{} errors, {} warnings", count(Severity::Error), count(Severity::Warning))?;
    match count(Severity::Suggestion) {
        0 => writeln!(out),
        some => writeln!(out, ", {some} suggestions"),
    }
}
