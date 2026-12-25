//! From the finished key frames to a finished film, one step at a time. A scene that is too full for one take is filmed in
//! stretches, each from the last frame of the one before, and nothing goes on from a take that is not as planned.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use underpaint_draw::Guide;
use underpaint_pack::{Video, part, takes};
use underpaint_schema::Scene;

use crate::Fault;
use crate::gate::{self, ANSWERS};
use crate::next::{PLAN, Step, fingerprint, folder, name};
use crate::shelf::Shelf;
use crate::stretch;
use crate::tries;

const SKILL: &str = "pack-and-review";

/// One take to be made.
struct Take<'a> {
    scene: &'a Scene,
    /// The scene file, with the seconds of a stretch.
    path: String,
    /// Where its pack and its reviews lie.
    to: PathBuf,
    /// The film, when it is there, and where to save it when it is not.
    film: Option<PathBuf>,
    save: PathBuf,
    /// The film that ends where this one begins.
    after: Option<PathBuf>,
}

/// The first step that is open between the key frames in `to` and the film.
pub(crate) fn film(scene: &Scene, path: &str, to: &Path, model: &Video) -> Result<Option<Step>, Fault> {
    let whole = last(path);
    let save = free(&folder(path).join("takes"), &name(path));
    let stretches = takes(scene, Guide::default(), model);
    if stretches.len() == 1 {
        let take = Take { scene, path: path.to_owned(), to: to.to_owned(), film: whole, save, after: None };
        return take.next(to, model);
    }
    let mut films: Vec<PathBuf> = Vec::new();
    for stretch in &stretches {
        let own = to.join(stretch::name(*stretch));
        let film = newest(gate::files(&own).unwrap_or_default());
        let take = Take {
            scene: &part(scene, *stretch),
            path: stretch::join(path, *stretch),
            save: free(&own, "take"),
            film: film.clone(),
            to: own,
            after: films.last().cloned(),
        };
        if let Some(step) = take.next(to, model)? {
            return Ok(Some(step));
        }
        films.extend(film);
    }
    let Some(whole) = whole.filter(|whole| when(whole) >= films.iter().filter_map(|film| when(film)).max()) else {
        let why = format!("all {} takes are as planned, and the film is not joined", films.len());
        return Ok(Some(step(path, "join the takes", why, vec![joined(&films, &save)])));
    };
    look(path, to, &whole)
}

impl Take<'_> {
    fn next(&self, work: &Path, model: &Video) -> Result<Option<Step>, Fault> {
        let (path, pack) = (&self.path, self.to.join("pack"));
        let there = gate::folders(&work.join("frames")).unwrap_or_default();
        let mut newest = there.iter().filter_map(|one| when(one.painted.as_deref()?)).max();
        newest = newest.max(self.after.as_deref().and_then(when));
        let plan = fingerprint(self.scene)?;
        let packed = fs::read_to_string(pack.join(PLAN)).ok();
        if newest > when(&pack.join(PLAN)) || packed.is_none_or(|packed| packed.trim() != plan) {
            let frames = (!there.is_empty()).then(|| format!(" --frames {}", work.join("frames").display()));
            let after = self.after.as_ref().map(|after| format!(" --after {}", after.display()));
            let (frames, after) = (frames.unwrap_or_default(), after.unwrap_or_default());
            let run = format!("underpaint pack {path} {} --model {}{frames}{after}", pack.display(), model.id);
            let why = "every key frame is as planned, and nothing is packed for the video model".to_owned();
            return Ok(Some(step(
                path,
                "pack the request for the film",
                why,
                vec!["underpaint models".to_owned(), run],
            )));
        }
        // A film that is older than the pack was made from another one.
        let Some(film) = self.film.as_ref().filter(|film| when(film) >= when(&pack.join(PLAN))) else {
            let mut why = "the pack is ready. Ask the service for the price of exactly this request, and a person for a yes to it"
                .to_owned();
            if let Some(old) = &self.film {
                why = format!("{why}. {} is older than the pack, so it does not show this plan", old.display());
            }
            for told in tries::before(path)? {
                why = why + ".\n       " + &told;
            }
            let run = vec![
                format!("underpaint ready {path} {0}/clay.mp4 {0}/prompt.txt", pack.display()),
                format!("send {}/request.json, and save the film as {}", pack.display(), self.save.display()),
            ];
            return Ok(Some(Step { pays: true, ..step(path, "send it to the video model", why, run) }));
        };
        look(path, &self.to, film)
    }
}

/// What is open about a film that came back.
fn look(path: &str, to: &Path, take: &Path) -> Result<Option<Step>, Fault> {
    let review = to.join(format!("review-{}", take.file_stem().unwrap_or_default().to_string_lossy()));
    let measured = review.join("review.json");
    let again = format!("underpaint review {path} {} {}", take.display(), review.display());
    if when(&measured) < when(take) {
        let why = format!("nobody has held {} against the plan", take.display());
        return Ok(Some(step(path, "look at the take", why, vec![again])));
    }
    if when(&review.join(ANSWERS)) < when(take) {
        let why = "the machine has measured the take, and nobody who does not know the script has seen it".to_owned();
        let run = vec![format!(
            "give {0}/film.png, {0}/things.png and {0}/questions.md to a fresh AI, and save its answers as {0}/{ANSWERS}",
            review.display()
        )];
        return Ok(Some(step(path, "ask a stranger what the take shows", why, run)));
    }
    let Some(said) = tries::about(path, take)? else {
        let measured: serde_json::Value = serde_json::from_slice(&fs::read(&measured)?)?;
        let first = if measured["good"] == false {
            "It is not as planned, so say first what is wrong"
        } else {
            "What was measured is as planned. That does not say that it is good"
        };
        let why = format!("no person has said what they think of {}. {first}", take.display());
        let run = vec![
            format!("show them the film, and {}/review.png", review.display()),
            format!(
                "underpaint record {path} {} good | bad \"their words\" --model MODEL --credits PRICE",
                take.display()
            ),
        ];
        return Ok(Some(step(path, "show the take, and write down what they say", why, run)));
    };
    if !said.good {
        let cause = said.cause.as_ref().map_or_else(
            || "Nobody has written down what caused it, and the same request mostly brings the same fault".to_owned(),
            |cause| format!("The cause: {cause}"),
        );
        let why = format!("{} was turned down: \"{}\". {cause}", take.display(), said.said);
        let run = vec![
            format!(
                "underpaint record {path} {} bad \"{}\" --cause \"what in the scene, the pictures or the words did it\"",
                take.display(),
                said.said.replace('"', "'")
            ),
            "change that, and run `underpaint next` again. When only chance did it, pack the same scene again"
                .to_owned(),
        ];
        return Ok(Some(step(path, "change what caused it", why, run)));
    }
    Ok(None)
}

/// The first name that no film in the folder has: "take-2.mp4". A take that was paid for is never written over.
fn free(of: &Path, name: &str) -> PathBuf {
    let mut number = 1;
    loop {
        let file = of.join(format!("{name}-{number}.mp4"));
        if !file.exists() {
            return file;
        }
        number += 1;
    }
}

/// Joins takes of which each begins with the last frame of the one before. That frame is shown once.
fn joined(films: &[PathBuf], to: &Path) -> String {
    let inputs: String = films.iter().map(|film| format!(" -i {}", film.display())).collect::<Vec<_>>().concat();
    let trimmed = (0..films.len())
        .map(|index| format!("[{index}:v]trim=start_frame={},setpts=PTS-STARTPTS[v{index}];", u8::from(index > 0)));
    let trimmed = trimmed.collect::<Vec<_>>().concat();
    let all = (0..films.len()).map(|index| format!("[v{index}]")).collect::<Vec<_>>().concat();
    format!(
        "ffmpeg{inputs} -filter_complex \"{trimmed}{all}concat=n={}[v]\" -map \"[v]\" -crf 14 {}",
        films.len(),
        to.display()
    )
}

fn step(path: &str, what: &'static str, why: String, run: Vec<String>) -> Step {
    Step { scene: path.to_owned(), what, why, run, skill: SKILL, pays: false }
}

fn when(file: &Path) -> Option<SystemTime> {
    fs::metadata(file).and_then(|known| known.modified()).ok()
}

fn newest(films: Vec<PathBuf>) -> Option<PathBuf> {
    let films = films.into_iter().filter(|file| file.extension().is_some_and(|kind| kind.eq_ignore_ascii_case("mp4")));
    films.max_by_key(|file| (when(file), file.clone()))
}

/// The newest take of a whole scene.
fn last(path: &str) -> Option<PathBuf> {
    let folder = folder(path);
    let file = Path::new(path).file_name()?.to_str()?;
    let takes = Shelf::new(&folder).ok()?.takes(file).into_iter().map(|take| folder.join(take));
    newest(takes.collect())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Duration;

    use underpaint_pack::SEEDANCE_2_5;
    use underpaint_schema::from_json;

    use super::{film, look};
    use crate::next::packed;
    use crate::tries::{Options, record};

    #[test]
    fn a_full_scene_goes_on_from_a_good_take_only() {
        let folder = std::env::temp_dir().join(format!("underpaint-takes-{}", std::process::id()));
        let path = folder.join("letter.scene.json");
        let (path, work) = (path.to_str().unwrap(), folder.join("work/letter"));
        let mut scene = from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        scene.shots.truncate(4);
        scene.shots[3].seconds = 1.0;
        for shot in &mut scene.shots {
            shot.story = Some(format!("The {} beats on the shutters. ", shot.id).repeat(40));
        }
        let step = || film(&scene, path, &work, &SEEDANCE_2_5).unwrap().unwrap();
        let first = step();
        assert!(first.what.starts_with("pack") && first.scene.contains("@0-"), "{first:?}");
        let stretch = crate::stretch::split(&first.scene).1.unwrap();
        let own = work.join(crate::stretch::name(stretch));
        fs::create_dir_all(own.join("pack")).unwrap();
        packed(&underpaint_pack::part(&scene, stretch), &own.join("pack")).unwrap();
        let take = own.join("take-1.mp4");
        fs::write(&take, "x").unwrap();
        let open = || look(path, &own, &take).unwrap().map(|step| step.what);
        assert_eq!(open(), Some("look at the take"));
        let review = own.join("review-take-1");
        fs::create_dir_all(&review).unwrap();
        fs::write(review.join("review.json"), "{ \"good\": false }").unwrap();
        fs::write(review.join("answers.md"), "x").unwrap();
        assert_eq!(open(), Some("show the take, and write down what they say"));
        let say = |good| {
            let said = (take.to_str().unwrap(), good, "their words");
            record(&scene, path, said, Options::default(), &mut Vec::new()).unwrap();
        };
        say(false);
        assert_eq!(open(), Some("change what caused it"));
        say(true);
        let second = step();
        assert!(second.run[1].contains("--after") && second.scene != first.scene, "{second:?}");
        // Another pack: what was good about the old take says nothing about it.
        let packed_at = fs::metadata(&take).unwrap().modified().unwrap() + Duration::from_secs(5);
        let plan = fs::File::options().write(true).open(own.join("pack/plan.txt")).unwrap();
        plan.set_modified(packed_at).unwrap();
        let again = step();
        assert!(again.pays && again.scene == first.scene && again.why.contains("older than the pack"), "{again:?}");
        assert!(again.run[1].ends_with("take-2.mp4"), "{again:?}");
        fs::remove_dir_all(&folder).unwrap();
    }
}
