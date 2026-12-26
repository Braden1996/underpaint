//! From the finished key frames to a finished film. A scene that is too full for one take is filmed in several. Each ends on the
//! very picture that the next one begins on, so none of them waits for another.

use std::fs;
use std::path::{Path, PathBuf};

use block_in_schema::Scene;
use serde_json::Value;
use underpaint_pack::{FILM, shared};

use crate::Fault;
use crate::closely::judged;
use crate::gate::{self, ANSWERS, belongs, folders};
use crate::next::{PLAN, Step, folder, name};
use crate::prepare::{Prepared, repaired};
use crate::print::{says, when};
use crate::shelf::Shelf;
use crate::tries;
use crate::uploads::{REQUEST, complete};

const SKILL: &str = "pack-and-review";

/// Everything that can be done now between the key frames in `to` and the film. `good` are the seconds of the key frames that may
/// go to the video model. Nothing when a pack is from another plan, or from other pictures.
pub(crate) fn steps(
    scene: &Scene,
    path: &str,
    to: &Path,
    plan: &Prepared,
    good: &[f32],
) -> Result<Option<Vec<Step>>, Fault> {
    let there = folders(&to.join(gate::FRAMES)).unwrap_or_default();
    let (mut open, mut films) = (Vec::new(), Vec::new());
    let mut waiting = false;
    let whole = last(path);
    for take in &plan.takes {
        let (own, part) = (plan.folder(to, *take), plan.scene(scene, *take));
        let pack = own.join("pack");
        if !repaired(&pack, &part)? && !says(&pack.join(PLAN), &plan.mark(&part, &plan.linked(scene, *take, &there))?) {
            return Ok(None);
        }
        let mut frames = there.iter().filter(|one| belongs(one.time, *take, scene));
        if !frames.all(|one| good.iter().any(|second| (second - one.time).abs() < 0.006)) {
            waiting = true;
            continue;
        }
        let alone = plan.takes.len() == 1;
        let film = if alone { whole.clone() } else { newest(gate::files(&own).unwrap_or_default()) };
        let save = if alone { free(&folder(path).join("takes"), &name(path)) } else { free(&own, "take") };
        let path = plan.path(path, *take);
        // A film that is older than its pack was made from another one.
        if let Some(film) = film.filter(|film| when(film) >= changed(&pack)) {
            let step = look(&path, &own, &film, &again(&pack, &save))?;
            waiting |= step.is_some();
            open.extend(step);
            films.push(film);
        } else {
            open.push(send(&path, &pack, &save)?);
            waiting = true;
        }
    }
    if waiting || plan.takes.len() == 1 {
        return Ok(Some(open));
    }
    let save = free(&folder(path).join("takes"), &name(path));
    let Some(whole) = whole.filter(|whole| when(whole) >= films.iter().filter_map(|film| when(film)).max()) else {
        let why = format!("all {} takes are as planned, and the film is not joined", films.len());
        let joins = shared(scene, &plan.takes);
        let goes_on: Vec<bool> = plan.takes.iter().map(|[from, _]| joins.contains(from)).collect();
        return Ok(Some(vec![step(path, "join the takes", why, vec![joined(&films, &goes_on, &save)])]));
    };
    let again = "`underpaint next` names the take to make again, once `record` says which one it is".to_owned();
    Ok(Some(look(path, to, &whole, &again)?.into_iter().collect()))
}

/// The last change of what a model gets to see: the film, the words and every picture.
fn changed(pack: &Path) -> Option<std::time::SystemTime> {
    let told: Option<Value> = fs::read(pack.join(REQUEST)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok());
    let medias = told.as_ref().and_then(|told| told["medias"].as_array()).into_iter().flatten();
    let files = medias.filter_map(|media| when(&pack.join(media["file"].as_str()?)));
    files.chain(when(&pack.join("prompt.txt"))).chain(when(&pack.join(FILM))).max()
}

fn again(pack: &Path, save: &Path) -> String {
    format!("send {}/{REQUEST} again, and save the film as {}", pack.display(), save.display())
}

/// A take that nobody has made yet.
fn send(path: &str, pack: &Path, save: &Path) -> Result<Step, Fault> {
    let mut why = "everything for it is ready, and it waits for no other take".to_owned();
    for told in tries::before(path)? {
        why = why + ".\n       " + &told;
    }
    let mut run = vec![format!("send {}/{REQUEST}, and save the film as {}", pack.display(), save.display())];
    if !complete(pack) {
        run.insert(0, "first upload what `upload.json` lists, and tell `underpaint uploaded`".to_owned());
    }
    Ok(Step { pays: true, ..step(path, "send it to the video model", why, run) })
}

/// What is open about a film that came back.
fn look(path: &str, to: &Path, take: &Path, again: &str) -> Result<Option<Step>, Fault> {
    let review = to.join(format!("review-{}", take.file_stem().unwrap_or_default().to_string_lossy()));
    let measured = review.join("review.json");
    let hold = format!("underpaint review {path} {} {}", take.display(), review.display());
    if when(&measured) < when(take) {
        let why = format!("nobody has held {} against the plan", take.display());
        return Ok(Some(step(path, "look at the take", why, vec![hold])));
    }
    let verdict = judged(&review.join(ANSWERS));
    if when(&review.join(ANSWERS)) < when(take) || verdict.is_none() {
        let why = "the machine has measured the take, and nobody who does not know the script has seen it".to_owned();
        let run = vec![format!(
            "give {0}/film.png, {0}/things.png, every {0}/every-*.png, {0}/cuts.png and {0}/questions.md to a fresh AI, and save its \
             answers as {0}/{ANSWERS}, with its verdict on the last line",
            review.display()
        )];
        return Ok(Some(step(path, "ask a stranger what the take shows", why, run)));
    }
    let Some(said) = tries::about(path, take)? else {
        let measured: Value = serde_json::from_slice(&fs::read(&measured)?)?;
        let first = if verdict == Some(false) {
            "The stranger says that it is not usable. Read why, change what caused it, and if you show it, say its faults first. \
             \"None of these is good enough\" is a normal answer"
        } else if measured["good"] == false {
            "It is not as planned, so say first what is wrong"
        } else {
            "What was measured is as planned. That does not say that it is good: say the faults first"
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
            format!("change that, and run `underpaint prepare {path}`. When only chance did it, {again}"),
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

/// Joins takes. One that goes on from the last picture of the one before shows that picture too, and it is shown once.
fn joined(films: &[PathBuf], goes_on: &[bool], to: &Path) -> String {
    let inputs: String = films.iter().map(|film| format!(" -i {}", film.display())).collect::<Vec<_>>().concat();
    let trimmed = goes_on.iter().enumerate().map(|(index, goes_on)| {
        format!("[{index}:v]trim=start_frame={},setpts=PTS-STARTPTS[v{index}];", u8::from(*goes_on))
    });
    let trimmed = trimmed.collect::<Vec<_>>().concat();
    let all = (0..films.len()).map(|index| format!("[v{index}]")).collect::<Vec<_>>().concat();
    format!(
        "ffmpeg{inputs} -filter_complex \"{trimmed}{all}concat=n={}[v]\" -map \"[v]\" -crf 14 {}",
        films.len(),
        to.display()
    )
}

fn step(path: &str, what: &'static str, why: String, run: Vec<String>) -> Step {
    Step::new(path, what, SKILL, why, run)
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
    use std::time::{Duration, SystemTime};

    use block_in_schema::from_json;

    use super::{joined, steps};
    use crate::prepare::{Options as Asked, Prepared};
    use crate::tries::{Options, record};

    #[test]
    fn takes_wait_for_their_pictures_and_not_for_each_other() {
        let folder = std::env::temp_dir().join(format!("underpaint-takes-{}", std::process::id()));
        let path = folder.join("letter.scene.json");
        let (path, work) = (path.to_str().unwrap(), folder.join("work/letter"));
        let mut scene = from_json(&fs::read("../../../examples/letter.scene.json").unwrap()).unwrap();
        scene.shots.truncate(4);
        scene.shots[3].seconds = 1.0;
        for shot in &mut scene.shots {
            shot.story = Some(format!("The {} beats on the shutters. ", shot.id).repeat(40));
        }
        let plan = Prepared::make(&scene, &work, &Asked::default()).unwrap();
        assert!(plan.takes.len() > 1, "{plan:?}");
        let open = |good: &[f32]| steps(&scene, path, &work, &plan, good).unwrap();
        // Nothing is packed.
        assert_eq!(open(&[]), None);
        fs::create_dir_all(work.join("frames/0.50-enters")).unwrap();
        let there = crate::gate::folders(&work.join("frames")).unwrap();
        for take in &plan.takes {
            let pack = plan.folder(&work, *take).join("pack");
            fs::create_dir_all(&pack).unwrap();
            let own = plan.scene(&scene, *take);
            fs::write(pack.join("plan.txt"), plan.mark(&own, &plan.linked(&scene, *take, &there)).unwrap()).unwrap();
            fs::write(pack.join("prompt.txt"), "x").unwrap();
        }
        // The first take waits for its picture, and the others have none.
        let some = open(&[]).unwrap();
        assert_eq!(some.len(), plan.takes.len() - 1, "{some:?}");
        let all = open(&[0.5]).unwrap();
        assert!(all.len() == plan.takes.len() && all.iter().all(|step| step.pays), "{all:?}");

        let own = plan.folder(&work, plan.takes[0]);
        let take = own.join("take-1.mp4");
        fs::write(&take, "x").unwrap();
        let first = || open(&[0.5]).unwrap()[0].clone();
        assert_eq!(first().what, "look at the take");
        let review = own.join("review-take-1");
        fs::create_dir_all(&review).unwrap();
        fs::write(review.join("review.json"), "{ \"good\": false }").unwrap();
        fs::write(review.join("answers.md"), "VERDICT: usable").unwrap();
        assert_eq!(first().what, "show the take, and write down what they say");
        let say = |good| {
            let said = (take.to_str().unwrap(), good, "their words");
            record(&scene, path, said, Options::default(), &mut Vec::new()).unwrap();
        };
        say(false);
        assert_eq!(first().what, "change what caused it");
        say(true);
        assert_eq!(open(&[0.5]).unwrap().len(), plan.takes.len() - 1);
        // Other words for the model: what was good about the old take says nothing about them.
        let words = fs::File::options().write(true).open(own.join("pack/prompt.txt")).unwrap();
        words.set_modified(SystemTime::now() + Duration::from_secs(5)).unwrap();
        let again = first();
        assert!(again.pays && again.run.last().unwrap().ends_with("take-2.mp4"), "{again:?}");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn only_a_take_that_goes_on_loses_its_first_picture() {
        let films = ["a.mp4", "b.mp4", "c.mp4"].map(Into::into);
        let line = joined(&films, &[false, true, false], std::path::Path::new("film.mp4"));
        for part in ["[0:v]trim=start_frame=0,", "[1:v]trim=start_frame=1,", "[2:v]trim=start_frame=0,", "concat=n=3"] {
            assert!(line.contains(part), "{line}");
        }
    }
}
