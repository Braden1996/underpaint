//! Offline SDK pages. Read the very modules installed by init, including their comments and defaults.
//! The public functions use declarations with explicit return types, so the signature ends before the body.

mod symbol;

use crate::LIBRARY;
pub use symbol::symbol;

const INTRO: &str = "# Underpaint scene SDK

Start with `scene.ts`. It imports functions from `./underpaint.ts` and exports a scene.
Use `import type { Shot } from './schema.ts'` for the raw data types.
A question mark marks an optional field. The index lists public names first.
Local types explain helper signatures. A caller supplies the fields shown and lets TypeScript infer those types.

1. Decide what to see, whose experience matters and what to discover later.
2. Stage one performance. Keep references to the actors and props. Take times from the script as you go.
3. Use `beat` for a preference, `cut` for the chosen shots and `expect` or `direction` for commitments.
4. Run `underpaint suggest scene.ts`. For changes on save, use `underpaint suggest scene.ts --watch --json`.
5. Inspect `underpaint sheet scene.ts sheet.png` and `underpaint animatic scene.ts film.mp4` before judging motion.

For [foot, paw and hand contact](moving.md) use `underpaint sdk moving`. For [gravity and impacts](causes.md) use `underpaint sdk causes`.
The [motion settings](schema-scene.md) control physical movement. [Camera motion](schema-language.md) describes a filming preference.

Run `underpaint sdk camera` for a page in the terminal. Each page also lives beside the script in `sdk/`.
Look up a single name with `underpaint sdk Motion`, `underpaint sdk Actor.say` or `underpaint sdk camera.orbit`.
Run `underpaint sdk language` for the directing catalogue, or read [the exact preference fields](schema-language.md).
Write the reason in a comment or `why`. Neither is read as a rule. Leave unknown preferences out.
Run `underpaint suggest scene.ts --types required` to insist on a compiler. Install TypeScript in the project
with `npm install --save-dev typescript@7.1.2` or point `UNDERPAINT_TSC` at its executable.
TypeScript checks shapes and spelling. Underpaint checks names, timing and the staged result.
Only execute scripts you trust. A script runs with your own account's permissions.

Distances are metres. Story times are seconds. Bearings turn clockwise from north.
World coordinates are east, north and up. Local offsets are right, forward and up.
Set `scene({ level: 12, ... })` for an elevated stage. A person's `lift` adds height there or on a carrier.
Use [scenery](stage.md) for floors, repeated slabs, pairs and openings. Each piece remains an ordinary prop.
In `cut`, start with `move: [\"lead\"]` for a runner, `between` for dialogue or `of: [jo, lee]` to fit both in shot.
Set `angle` to see over them. For exact marks, set [CameraPath](moving.md) with `eye` and `at`. Put only changes in `to`.
Run `suggest` without `--beat` to compare cameras and cuts from the existing performance.
Looks, inserts, contact, approaches, dialogue, stops and repeated views can invite an edit.
Read `tradeoff` before `try`. Keep the group if the shared response matters more than a `reaction-close-up`.
For `speaker-obscured`, compare angles. For `listener-hold`, move the picture cut and leave speech in place.
Use [held](stage.md) with a hold action. A free prop follows the hand into any later position keys.
A shot can repeat earlier performance time. Its place in the edit still advances.

";

/// Print a fenced listing even when a field comment already contains Markdown.
fn listing(language: &str, body: &str) -> String {
    let longest = body.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    format!("{fence}{language}\n{body}\n{fence}")
}

fn example(topic: &str) -> String {
    let code = match topic {
        "underpaint" => {
            "const news = beat('news', { from: told, until: reply, subject: nora, rhythm: 'hold' });
const talk = between(nora, porter);
const filmLanguage = { beats: [news] };
const shots = cut(
  talk.both({ id: 'arrives', until: told, size: 'wide', lens: 35 }),
  talk.over(nora, { id: 'waits', until: reply, size: 'medium close', lens: 75 }),
);"
        }
        "camera" => {
            "import { camera, cut } from './underpaint.ts';
const shots = cut({
  id: 'sea', of: traveller, seconds: 6, size: 'medium', lens: 35,
  rig: camera.rig(
    camera.subject(),
    camera.orbit({ degrees: 180 }),
    camera.dolly({ distanceRatio: 1.3, span: [0.5, 1] }),
  ),
});"
        }
        "moving" => {
            "const lands = drop.at + fallTime(1.25);
const race = scene({
  id: 'race', cast: [jo], props: [hound.props, ball], causes: [drop], shots,
  motion: { feet: [jo], stride: [jo], paws: [hound.trunk], protect: [[lands - 0.2, lands + 0.2]] },
});"
        }
        _ => return String::new(),
    };
    listing("ts", code)
}

fn introduction(topic: &str) -> (&'static str, &'static str) {
    match topic {
        "underpaint" => (
            "Scenes, beats and cuts",
            "Build a [scene](schema.md) with `scene()`. Pass your [shots](schema-shots.md) to `cut(...takes)`.
A take can use `seconds` or `until`. A [beat](schema-language.md) describes part of the performance, even across cuts.
A shot decides how to film it. For two people, `between()` returns the three choices in Dialogue.

{example}

Pass both `filmLanguage` and `shots` to `scene()`. Use the actors' clocks for `told` and `reply`.",
        ),
        "actor" => (
            "Actors and their clocks",
            "Use `actor()` and chain actions in order. `Actor.id` is the name, `Actor.now` is the current second and `Actor.place` is the latest planned place. Save `now` before the next action. Use `together()` to bring clocks into step. See [Action](schema-cast.md) for each hand, pose and other option.",
        ),
        "stage" => (
            "Places, props and rooms",
            "Use `[east, north]` for a place. Pass actors and [props](schema-stage.md) directly to helpers. A plain string is checked only when Underpaint loads the scene. Wall thickness defaults to 0.2 metres, height to 2.8 metres and `beside()` leaves a gap of 0.45 metres. Here `Spot` describes a place. The [cast schema](schema-cast.md) uses that name for a point on a body.",
        ),
        "moving" => (
            "Movement and animals",
            "Keys and camera paths use the scene clock. The default STEP is 1/12 second. Supply a positive step. The callback also runs just outside the requested interval to preserve motion at the ends.

To stage a runner alongside a hound, keep the actor `jo`, the result of `beast()` and the [ball release](causes.md). Pass their references to `scene()`. The [raw Motion fields](schema-scene.md) use ids in JSON.

{example}

`feet` steadies planted feet. `stride` coordinates running, including torso and arms. Every `protect` pair contains a nonnegative start and a later end in scene seconds. All runners using `stride` retain the recorded gait across those contacts.
`paws` fits the four legs of a complete beast. Use its trunk id. The jointed guide shows the legs. Set `hands: true` for small reachable grip corrections across the cast. An invalid id, wrong target kind or malformed interval gives `invalid-motion`.

Measure first with `underpaint motion scene.ts baseline --check-only --guide jointed`. Omit `--check-only` to try local repairs. Use `underpaint optimize scene.ts comparison --preview` to consider performance and cameras together. Choose a new folder each time. Check the candidate with the intended guide before adopting changes.",
        ),
        "causes" => (
            "Causes and physical events",
            "Keep an event in a variable. Time a reaction from it with `actor.reacts(event)`. The About type on this page belongs to `cause()`.

For a ball dropped from rest, set `const drop = cause('drop', { at: 1, does: 'A ball drops.' })`. Give the [prop](schema-stage.md) `lift: 1.25` and `body: { until: drop.id, weight: 0.3 }`. Include the ball in `props` and the release in `causes`.
Let physics supply its trajectory. To animate a self-propelled prop use `moves` with `movedBy` instead. Estimate a free fall with `fallTime` and inspect the simulation with `underpaint impacts scene.ts --json`. See [movement and contacts](moving.md) for the runner and hound.",
        ),
        "library" => (
            "Movie and library helpers",
            "Export a movie from movie.ts beside the scenes. Reuse a Kept entry through its as() method. The About type on this page describes one library entry.",
        ),
        "camera" => (
            "Camera controls and recipes",
            "Each function below is a member of `camera`. For the rig of a take use `camera.rig(base, ...cues)` or one recipe.
See [CameraBase and CameraCue](schema-rig.md) for every option and [Shot](schema-shots.md) for framing and older moves.
`Options` takes the fields of the named cue except `kind`. `BaseOptions` does the same for a base.

{example}

The orbit runs for six seconds. The camera begins to pull away halfway through.
For a still view, use `operator: 'locked'` with `rig: camera.rig(camera.subject())`.
For a rider's point of view, try a mount with `anchor: 'eyes'`, `offset: [0, 0.4, 0]` and `aim: [0, 8, 0]`.
Choose a visible subject on the road. Check the horizon and possible obstructions in the animatic.",
        ),
        "schema" => (
            "Scene and movie files",
            "Export a Scene from a scene file. A Movie in movie.ts can share [library entries and sequences](schema-movie.md) across scenes.
See [directions and promises](schema-scene.md) for constraints and [preferences](schema-language.md) for optional cues.",
        ),
        "schema-rig" => (
            "Camera data",
            "Use world points with fixed and local offsets with route and mount. Every cue lasts for the full shot unless span is given. Overlapping writers of the same channel conflict. A dolly zoom owns distance and lens.",
        ),
        "schema-language" => (
            "Intent and pacing",
            "A movie, sequence and scene placement can each set Preferences. A scene uses FilmLanguage. Local fields win. An empty list clears inherited styles. An omitted preference stays open. A beat can override the scene for its interval.",
        ),
        "schema-cast" => {
            ("Actors and action data", "Find a kind in Action to inspect the underlying fields of an actor method.")
        }
        "schema-look" => {
            ("Light, sets and clothing", "These types describe the stage, appearances and changes of costume or place.")
        }
        "schema-movie" => (
            "Sequences and library data",
            "Use movie.ts for the shared look, references, scene order and sequence defaults. Style.lens is descriptive text. A shot still needs its focal length in millimetres.",
        ),
        "schema-shots" => (
            "Shots and legacy cameras",
            "The lens and size together determine distance. Legacy orbits sweep 35 degrees and cranes change elevation by 22 degrees. A path supplies eye and aim directly. Steadicam and handheld can still add sway. A rig replaces both move and path.",
        ),
        "schema-scene" => (
            "Guide, motion and commitments",
            "These fields belong to [Scene](schema.md). Guide blur changes the rehearsal sent to a model. Expect and Direction express requirements. See [worked motion settings](moving.md) for runner, hand and animal contacts.",
        ),
        "schema-sound" => {
            ("Voices and sounds", "Use the scene clock for sound cues, including those that accompany an action.")
        }
        "schema-stage" => {
            ("Objects and physics", "Prop describes a staged thing. Key animates it. Body gives it physical behaviour.")
        }
        _ => ("Scene types", "Generated from the scene schema."),
    }
}

fn signature<'a>(first: &'a str, lines: &mut std::str::Lines<'a>) -> String {
    let mut text = first.trim().to_owned();
    let mut balance = 0_i32;
    loop {
        let last = text.lines().next_back().unwrap_or_default();
        for letter in last.chars() {
            match letter {
                '(' => balance += 1,
                ')' => balance -= 1,
                _ => {}
            }
        }
        if balance == 0 && text.ends_with(" {") {
            text.truncate(text.len() - 2);
            break;
        }
        let Some(next) = lines.next() else { break };
        text.push('\n');
        text.push_str(next.trim_end());
    }
    text
}

fn type_text<'a>(first: &'a str, lines: &mut std::str::Lines<'a>) -> String {
    let mut text = first.to_owned();
    let mut depth = 0_i32;
    loop {
        let last = text.lines().next_back().unwrap_or_default();
        for letter in last.chars() {
            match letter {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
        }
        if depth == 0 && (last.ends_with(';') || last == "}") {
            break;
        }
        let Some(next) = lines.next() else { break };
        text.push('\n');
        text.push_str(next.trim_end());
    }
    text
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Access {
    Public,
    Module,
    Local,
}

impl Access {
    const fn row(self) -> (usize, &'static str) {
        match self {
            Self::Public => (0, ""),
            Self::Module => (1, " (stage.ts only)"),
            Self::Local => (2, " (local type)"),
        }
    }
}

/// These declarations mirror the SDK's small set of conventions. No evaluation of scenes or helpers.
fn declarations(topic: &str, source: &str) -> Vec<(Access, String, String)> {
    let mut result = Vec::new();
    let mut lines = source.lines();
    let mut note = String::new();
    let mut actor = false;
    while let Some(line) = lines.next() {
        let stripped = line.trim();
        if stripped.starts_with("/**") {
            stripped.clone_into(&mut note);
            while !note.ends_with("*/") {
                let Some(next) = lines.next() else { break };
                note.push('\n');
                note.push_str(next.trim_end());
            }
            continue;
        }
        if stripped.is_empty() {
            continue;
        }
        let doc = std::mem::take(&mut note);
        let decl = line.strip_prefix("export ").unwrap_or(line);
        // The compatibility aliases have full entries on their own topic pages.
        if decl.starts_with("type {") || decl.starts_with("type *") || topic == "schema" && decl.starts_with("type ") {
            continue;
        }
        if actor && line == "}" {
            actor = false;
        }
        let (title, code) = if let Some(rest) = decl.strip_prefix("function ").filter(|_| line.starts_with("export ")) {
            let name = rest.split(['(', '<']).next().unwrap_or_default();
            let title = if topic == "camera" { format!("camera.{name}") } else { name.to_owned() };
            (title, signature(rest, &mut lines))
        } else if let Some(rest) = line.strip_prefix("export const ") {
            (rest.split_whitespace().next().unwrap_or_default().to_owned(), decl.to_owned())
        } else if let Some(rest) = decl.strip_prefix("type ").or_else(|| decl.strip_prefix("interface ")) {
            let name = rest.split([' ', '<']).next().unwrap_or_default();
            (name.to_owned(), type_text(decl, &mut lines))
        } else if decl == "class Actor {" {
            actor = true;
            ("Actor".to_owned(), "class Actor".to_owned())
        } else if let Some(method) = line.strip_prefix("  ").filter(|_| actor) {
            let field = method.strip_prefix("readonly ").unwrap_or(method);
            let Some((name, _)) = field.split_once(['(', ':', ' ']) else { continue };
            if name.is_empty() || !name.chars().all(char::is_alphabetic) {
                continue;
            }
            let code = if field.ends_with(';') { method.to_owned() } else { signature(method, &mut lines) };
            (format!("Actor.{name}"), code)
        } else {
            continue;
        };
        let words = doc
            .trim_start_matches("/**")
            .trim_end_matches("*/")
            .lines()
            .map(|row| row.trim().trim_start_matches('*').trim())
            .flat_map(str::split_whitespace)
            .collect::<Vec<_>>()
            .join(" ");
        let detail = if words.is_empty() { String::new() } else { format!("{}\n\n", words.trim()) };
        let access = if topic == "stage" && matches!(title.as_str(), "TALKING" | "round" | "nameOf" | "placeOf") {
            Access::Module
        } else if line.starts_with("export ") || title.starts_with("Actor.") {
            Access::Public
        } else {
            Access::Local
        };
        let signature = listing("text", &code);
        result.push((access, title, format!("{detail}{signature}\n")));
    }
    result.sort_by_key(|entry| entry.0);
    result
}

/// Relative paths and complete Markdown pages, usable in a new project and from the terminal.
pub fn reference() -> Vec<(String, String)> {
    let mut index = INTRO.to_owned();
    let mut pages = Vec::new();
    let mut library = LIBRARY;
    library.sort_by_key(|(name, _)| (name.starts_with("schema"), *name != "underpaint.ts", *name != "camera.ts"));
    for (name, source) in library {
        let topic = name.trim_end_matches(".ts");
        let (heading, description) = introduction(topic);
        let description = description.replace("{example}", &example(topic));
        let mut page = format!("# {heading}\n\n[All topics](README.md)\n\n{description}\n");
        let mut entries = [Vec::new(), Vec::new(), Vec::new()];
        for (access, title, content) in declarations(topic, source) {
            let (row, qualifier) = access.row();
            entries[row].push(format!("`{title}`"));
            page.extend(["\n## ", &title, qualifier, "\n\n", &content]);
        }
        index.extend(["## [", heading, "](", topic, ".md)\n\n", &entries[0].join(", "), "\n\n"]);
        for (names, label) in entries[1..].iter().zip(["From `./stage.ts` only", "Local types"]) {
            if !names.is_empty() {
                index.extend([label, " · ", &names.join(", "), "\n\n"]);
            }
        }
        pages.push((format!("sdk/{topic}.md"), page));
    }
    pages.insert(0, ("sdk/README.md".to_owned(), index.trim_end().to_owned() + "\n"));
    pages
}

#[cfg(test)]
mod tests;
