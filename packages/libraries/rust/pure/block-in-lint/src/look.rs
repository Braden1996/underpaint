//! How far the look of each shot is decided: its light, its materials, its place, its depth, and whether the plan and the words
//! say the same.
//!
//! The score is about what somebody has said or shown, and not about how the plan is painted. Textures in the guide film would
//! be copied, as its poses are. It cannot see whether a picture is good, or whether it shows what the words say.

use block_in_facts::{behind, seen};
use block_in_motion::Stage;
use block_in_schema::{Material, Scene, Shot, Size, Sky};
use serde::Serialize;

use crate::light::{has, known, pictured, told, words};

/// The most points for each part. All of them make 100.
const LIGHT: f32 = 25.0;
const MATERIALS: f32 = 20.0;
const PLACE: f32 = 25.0;
const DEPTH: f32 = 15.0;
const AGREES: f32 = 15.0;
/// Of those for the place, what a picture of it is worth. The others are for words.
const PICTURE: f32 = 15.0;
/// Of those for the light, what its source is worth. The others are for its colour and how hard it is.
const SOURCE: f32 = 15.0;
/// Words that carry something, in the description of a place that is full.
const FULL: usize = 24;
/// A surface with less than this share of the picture is not missed.
const SMALL: f32 = 0.06;
/// How much nearer than the subject the front of a picture is, and how much further away its back.
const NEAR: f32 = 0.7;
const FAR: f32 = 1.5;
const DARK: [&str; 6] = ["night", "midnight", "moonlight", "moonlit", "moon", "nighttime"];
const BRIGHT: [&str; 7] = ["noon", "midday", "sunlight", "sunlit", "sunshine", "daylight", "daytime"];

/// What a look is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Part {
    Light,
    Materials,
    Place,
    Depth,
    /// Whether the plan and the words say the same.
    Agrees,
}

/// Something that nobody has decided, in the shots where it is missing.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gap {
    pub part: Part,
    /// The points that the whole scene gains when it is settled.
    pub worth: f32,
    pub shots: Vec<String>,
    /// The scene's clock where it is missing first.
    pub at: f32,
    pub message: String,
    pub fix: String,
}

/// One shot, from 0 to 100.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ShotLook {
    pub shot: String,
    pub score: f32,
    /// The points for each part.
    pub parts: Vec<(Part, f32)>,
}

/// The look of a scene.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Look {
    /// From 0 to 100. A long shot counts for more than a short one.
    pub score: f32,
    pub shots: Vec<ShotLook>,
    /// What to settle, the most useful first.
    pub gaps: Vec<Gap>,
}

/// How far the look of this scene is decided.
pub fn look(scene: &Scene) -> Look {
    let stage = Stage::new(scene);
    let long = scene.shots.iter().map(|shot| shot.seconds).sum::<f32>().max(0.01);
    let mut look = Look { score: 0.0, shots: Vec::new(), gaps: Vec::new() };
    for shot in &scene.shots {
        let time = shot.from + shot.seconds / 2.0;
        let judged = [
            light(scene, shot, time),
            materials(&stage, shot, time),
            place(scene, shot, time),
            depth(&stage, shot, time),
            agrees(scene, time),
        ];
        let share = shot.seconds / long;
        let mut parts = Vec::new();
        for Judged { part, points, most, missing } in judged {
            parts.push((part, points));
            look.score += points * share;
            let lost = (most - points) * share;
            let (message, fix) = match missing {
                Some(missing) if lost > 0.0 => missing,
                _ => continue,
            };
            match look.gaps.iter_mut().find(|gap| gap.part == part && gap.message == message) {
                Some(gap) => {
                    gap.worth += lost;
                    gap.shots.push(shot.id.clone());
                }
                None => {
                    look.gaps.push(Gap {
                        part,
                        worth: lost,
                        shots: vec![shot.id.clone()],
                        at: shot.from,
                        message,
                        fix,
                    });
                }
            }
        }
        look.shots.push(ShotLook { shot: shot.id.clone(), score: parts.iter().map(|(_, points)| points).sum(), parts });
    }
    look.gaps.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    look
}

/// The points for one part of a shot, and what is missing with a way to settle it.
struct Judged {
    part: Part,
    points: f32,
    most: f32,
    missing: Option<(String, String)>,
}

impl Judged {
    fn new(part: Part, points: f32, most: f32, missing: (&str, &str)) -> Self {
        Self { part, points, most, missing: Some((missing.0.to_owned(), missing.1.to_owned())) }
    }
}

fn light(scene: &Scene, shot: &Shot, time: f32) -> Judged {
    let known = known(scene, shot, time);
    let points = if known.source { SOURCE } else { 0.0 } + if known.kind { LIGHT - SOURCE } else { 0.0 };
    let missing = if known.source {
        (
            "nobody says what colour the light has, or how hard it is",
            "add it to the \"look\" of the place: \"warm and low\", \"cold, hard, deep shadows\"",
        )
    } else {
        (
            "nobody says where the light comes from",
            "say in the \"look\" of the place what gives the light and from which side: \"a hearth on the left and one candle\"",
        )
    };
    Judged::new(Part::Light, points, LIGHT, missing)
}

/// The share of what is behind the people that somebody has described.
fn materials(stage: &Stage<'_>, shot: &Shot, time: f32) -> Judged {
    let scene = stage.scene();
    let surfaces = behind(stage, shot, time).surfaces;
    let described = |id: &str| {
        let parts = scene.props.iter().filter(|prop| prop.id == id || prop.on.as_deref() == Some(id));
        parts.into_iter().any(|prop| prop.look.is_some() || prop.image.is_some())
    };
    let blank: Vec<&(String, f32)> = surfaces.iter().filter(|(id, share)| *share > SMALL && !described(id)).collect();
    if blank.is_empty() || pictured(scene, shot, time) {
        return Judged { part: Part::Materials, points: MATERIALS, most: MATERIALS, missing: None };
    }
    let all: f32 = surfaces.iter().map(|(_, share)| share).sum();
    let open: f32 = blank.iter().map(|(_, share)| share).sum();
    let points = MATERIALS * (1.0 - open / all.max(0.01));
    let names: Vec<String> = blank.iter().take(3).map(|(id, _)| format!("\"{id}\"")).collect();
    let names = names.join(", ");
    let missing = Some((
        format!("nobody says what these surfaces are made of: {names}"),
        "give each a \"look\": what it is made of, how old it is, and what has happened to it".to_owned(),
    ));
    Judged { part: Part::Materials, points, most: MATERIALS, missing }
}

fn place(scene: &Scene, shot: &Shot, time: f32) -> Judged {
    let seen = pictured(scene, shot, time);
    let count = words(&told(scene, time)).filter(|word| word.chars().count() > 3).count();
    let full =
        (f32::from(u16::try_from(count.min(FULL)).unwrap_or(0)) / f32::from(u16::try_from(FULL).unwrap_or(1))).min(1.0);
    let said = (PLACE - PICTURE) * if seen { 1.0 } else { full };
    let missing = if count == 0 {
        (
            "there is no picture of the place, and no words about it",
            "write its \"look\", make its picture from `underpaint plates`, and give the scene that \"image\"",
        )
    } else {
        (
            "there is no finished picture of the place",
            "make one from `underpaint plates`, and give the scene, or this place, that \"image\"",
        )
    };
    Judged::new(Part::Place, said + if seen { PICTURE } else { 0.0 }, PLACE, missing)
}

/// Something in front, the subject, and something behind.
fn depth(stage: &Stage<'_>, shot: &Shot, time: f32) -> Judged {
    let close = matches!(shot.size, Size::MediumClose | Size::Close | Size::ExtremeClose);
    let seen = seen(stage, shot, time);
    let Some(own) = seen.iter().find(|one| one.name == shot.of).map(|one| one.far).filter(|_| !close) else {
        return Judged { part: Part::Depth, points: DEPTH, most: DEPTH, missing: None };
    };
    let layer =
        |inside: &dyn Fn(f32) -> bool| seen.iter().any(|one| one.name != shot.of && one.shown > 0.2 && inside(one.far));
    let (front, back) = (layer(&|far| far < own * NEAR), layer(&|far| far > own * FAR));
    let half = |there: bool| if there { DEPTH / 2.0 } else { 0.0 };
    let missing = match (front, back) {
        (false, true) => (
            "nothing stands between the camera and the subject",
            "let the camera look past something near: a door frame, a shoulder, a railing. It makes the picture deep",
        ),
        (true, false) => (
            "nothing is far behind the subject",
            "let the place go on behind them: a door to another room, a street, a far wall",
        ),
        _ => (
            "everything stands at one distance from the camera",
            "put something near into one side of the picture, and let the place go on behind the subject",
        ),
    };
    Judged::new(Part::Depth, half(front) + half(back), DEPTH, missing)
}

/// Whether the light and the materials of the plan are those of the words. Without a word about it nothing can disagree.
fn agrees(scene: &Scene, time: f32) -> Judged {
    let said = told(scene, time);
    let plan = matches!(scene.light.sky, Sky::Night | Sky::Dusk);
    let wrong = if has(&said, &DARK) && !has(&said, &BRIGHT) && !plan {
        Some((
            "the words say night, and the plan has the light of a day".to_owned(),
            "set \"light\": { \"sky\": \"night\" }".to_owned(),
        ))
    } else if has(&said, &BRIGHT) && !has(&said, &DARK) && plan {
        Some((
            "the words say day, and the plan has the light of a night".to_owned(),
            "set \"light\": { \"sky\": \"day\" }".to_owned(),
        ))
    } else {
        other(scene)
    };
    Judged { part: Part::Agrees, points: if wrong.is_some() { 0.0 } else { AGREES }, most: AGREES, missing: wrong }
}

/// Stone and brick go together in one wall, so neither is a fault in the other.
const MASONRY: [&str; 7] = ["stone", "granite", "marble", "slate", "flagstones", "brick", "bricks"];
/// The words for each material. The usual one of a prop says nothing.
const MADE: [(Material, &[&str]); 5] = [
    (Material::Wood, &["wood", "wooden", "oak", "pine", "timber", "plank", "planks"]),
    (Material::Stone, &MASONRY),
    (Material::Brick, &MASONRY),
    (Material::Metal, &["metal", "steel", "iron", "brass", "copper", "aluminium"]),
    (Material::Cloth, &["cloth", "linen", "canvas", "velvet", "wool", "silk"]),
];

fn other(scene: &Scene) -> Option<(String, String)> {
    let prop = scene.props.iter().find_map(|prop| {
        let look = prop.look.as_deref()?;
        let own = MADE.iter().find(|(made, _)| *made == prop.material)?;
        let another = MADE.iter().find(|(made, names)| *made != prop.material && has(look, names))?;
        (!has(look, own.1)).then_some((prop, own.0, another.0))
    });
    let (prop, own, said) = prop?;
    Some((
        format!("\"{}\" is {own:?} in the plan and {said:?} in its words", prop.id).to_lowercase(),
        "let its \"material\" and its \"look\" say the same".to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Scene, Sky, from_json};

    use super::{Part, look};

    fn letter() -> Scene {
        from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    fn missing(scene: &Scene) -> Vec<Part> {
        let mut parts: Vec<Part> = look(scene).gaps.iter().map(|gap| gap.part).collect();
        parts.sort_unstable();
        parts.dedup();
        parts
    }

    #[test]
    fn a_picture_of_the_place_settles_light_materials_and_place() {
        let mut scene = letter();
        let before = look(&scene);
        assert!(missing(&scene).contains(&Part::Place), "{before:?}");
        scene.image = Some("tavern.jpg".to_owned());
        let after = look(&scene);
        assert!(after.score > before.score + 10.0 && after.score <= 100.01, "{after:?}");
        assert!(missing(&scene).iter().all(|part| *part == Part::Depth), "{after:?}");
        // What is missing makes up for all that is lost.
        let lost: f32 = before.gaps.iter().map(|gap| gap.worth).sum();
        assert!((before.score + lost - 100.0).abs() < 0.1, "{before:?}");
    }

    #[test]
    fn words_and_a_plan_that_say_different_things_are_found() {
        let mut scene = letter();
        assert!(!missing(&scene).contains(&Part::Agrees));
        scene.light.sky = Sky::Day;
        assert!(missing(&scene).contains(&Part::Agrees), "the words say night");
    }

    #[test]
    fn a_scene_without_words_has_almost_nothing() {
        let mut scene = letter();
        scene.look = None;
        for prop in &mut scene.props {
            (prop.look, prop.glow) = (None, None);
        }
        let bare = look(&scene);
        assert!(bare.score < 45.0, "{bare:?}");
        assert!(bare.gaps.windows(2).all(|two| two[0].worth >= two[1].worth));
    }
}
