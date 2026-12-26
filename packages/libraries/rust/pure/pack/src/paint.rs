//! The request for one key frame: the plan from Underpaint, the approved pictures of what is in it, and the words for that
//! one moment. Blur belongs in the guide film. The words of a picture never name it, because it comes out as brush strokes.

use std::collections::BTreeMap;

use block_in_facts::{Body, Seen, bodies, seen};
use block_in_motion::Stage;
use block_in_schema::{Action, Performer, Scene, Scenery, Shot, Worn};
use serde::Serialize;

use crate::crisp::crisp;
use crate::deed::MINE;
use crate::deeds::deeds;
use crate::grips::midair;
use crate::models::{Image, fitting};
use crate::order::Like;
use crate::setting::{At, article, setting};
use crate::turning::{around, halfway, short, worn};
use crate::words::{capital, named, plain, sentence};
use crate::{Media, Of, pictures};

/// The name of the plan in a request.
pub const PLAN: &str = "plan.png";

/// Things that somebody does at once. More are a list, and a picture shows one moment.
const DOES: usize = 3;

/// The share of the picture's height from which on a viewer sees what a body does.
const LARGE: f32 = 0.2;

/// The settings of one picture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Painting {
    pub model: &'static str,
    pub aspect_ratio: &'static str,
    pub resolution: &'static str,
    #[serde(flatten)]
    pub settings: BTreeMap<&'static str, &'static str>,
    pub prompt: String,
    /// The plan first, and then the pictures by their path from the scene file.
    pub medias: Vec<Media>,
    /// What the scene says about blur, and the words do not.
    #[serde(skip)]
    pub left_out: Vec<String>,
    /// What the scene does not say, and an image model then makes up.
    #[serde(skip)]
    pub unsaid: Vec<String>,
}

/// Whether a stiff plan would be copied: somebody runs, falls, fights or does something with the whole body. The words
/// say what the body does, and a soft plan only where it is.
pub fn lively(scene: &Scene, time: f32) -> bool {
    use block_in_schema::Pace::Run;
    scene.cast.iter().flat_map(|person| &person.actions).any(|action| {
        let (start, end) = action.time();
        let hard = matches!(action, Action::Walk { pace: Run, .. } | Action::Stunt { .. } | Action::Strike { .. });
        hard && (start - 0.1..=end + 0.3).contains(&time)
    })
}

/// The request for the picture at this second of the scene, or everything that the model would refuse. `like` are other frames
/// of the film that show what this one shares with them.
pub fn paint(
    scene: &Scene,
    shot: &Shot,
    time: f32,
    model: &Image,
    soft: bool,
    like: &[Like],
) -> Result<Painting, Vec<String>> {
    let stage = Stage::new(scene);
    let all = seen(&stage, shot, time);
    let here = |id: &str| all.iter().any(|one| one.name == id && one.shown > 0.05);
    let shown: Vec<(Of<'_>, &str)> = pictures(scene)
        .into_iter()
        .filter(|(of, _)| match of {
            // Whoever has changed clothes is not shown in the old ones.
            Of::One(id) => here(id) && worn(scene, id, time).contains(&0),
            Of::Face(id) => here(id),
            Of::Outfit(id, number) => here(id) && worn(scene, id, time).contains(number),
            Of::Scenery(index) | Of::Above(index) => around(scene, time).contains(index),
            Of::Shot(id) => *id == shot.id,
            Of::Place => true,
            // A place with a sky of its own is not under the one of the scene.
            Of::Sky => !around(scene, time).iter().any(|index| scene.scenery[*index].sky.is_some()),
        })
        .collect();
    let mut refused = Vec::new();
    if shown.len() >= model.images {
        let count = shown.len();
        refused.push(format!("{count} pictures and the plan. {} takes {} in all", model.name, model.images));
    }
    let shape = fitting(model.shapes, scene.picture);
    if let Err(why) = &shape {
        refused.push(why.clone());
    }
    let Ok(aspect_ratio) = shape else { return Err(refused) };
    if !refused.is_empty() {
        return Err(refused);
    }
    let moment = Moment { stage: &stage, shot, time, pictures: &shown };
    // The approved pictures go first. What has no room after them is told in words all the same.
    let like = &like[..like.len().min(model.images - shown.len() - 1)];
    let others = like.iter().enumerate().map(|(index, one)| one.told(shown.len() + 2 + index));
    let others = others.collect::<Vec<_>>().join(" ");
    let parts = [plan(soft), moment.place(), others, moment.people(&all), LAST.to_owned()];
    let mut left_out = Vec::new();
    let parts = parts.iter().map(|part| crisp(part, &mut left_out)).filter(|part| !part.is_empty());
    let medias = std::iter::once(PLAN)
        .chain(shown.iter().map(|(_, file)| *file))
        .chain(like.iter().map(|one| one.file.as_str()));
    Ok(Painting {
        model: model.id,
        aspect_ratio,
        resolution: model.size,
        settings: model.settings.iter().copied().collect(),
        prompt: parts.collect::<Vec<_>>().join("\n\n") + "\n",
        medias: medias.map(|file| Media::new("image_references", file)).collect(),
        left_out,
        unsaid: moment.unsaid(&all),
    })
}

const LAST: &str = "Every head, hand and body has the proportions of the plan. Cloth, hair and dust are on their way, \
                    feet and hands press on what they touch, and the light comes from the lamps and the sky of this place.";

fn plan(soft: bool) -> String {
    let soft = if soft {
        " Its soft shapes only mark where somebody is. What the body does is in the words below."
    } else {
        ""
    };
    format!(
        "One frame of a finished film, a crisp instant in the middle of what happens. Image 1 is only the plan: take from it \
         the camera, the lens, and the place, the size and the direction of everybody. Its bodies, surfaces and colours \
         are stand-ins.{soft}"
    )
}

struct Moment<'a> {
    stage: &'a Stage<'a>,
    shot: &'a Shot,
    time: f32,
    pictures: &'a [(Of<'a>, &'a str)],
}

impl Moment<'_> {
    /// The number of a picture. The plan is the first.
    fn image(&self, what: Of<'_>) -> Option<usize> {
        self.pictures.iter().position(|(of, _)| *of == what).map(|index| index + 2)
    }

    fn place(&self) -> String {
        let scene = self.stage.scene();
        let mut lines: Vec<String> = scene.look.as_deref().map(sentence).into_iter().collect();
        lines.extend(self.image(Of::Place).map(|number| format!("Image {number} is the place, with its light.")));
        lines.extend(self.scenery());
        lines.extend(self.image(Of::Sky).map(|number| format!("Image {number} is the sky.")));
        let share = (self.time - self.shot.from) / self.shot.seconds.max(0.01);
        let room = setting(self.stage, self.shot, At::Share(share), self.image(Of::Shot(&self.shot.id)));
        lines.extend(room.into_iter().map(|line| line.text));
        let props = scene.props.iter().filter_map(|prop| Some((prop, self.image(Of::One(&prop.id))?)));
        lines.extend(props.map(|(prop, number)| {
            let look = prop.look.as_deref().map_or_else(|| format!("the {}", plain(&prop.id)), article);
            sentence(&format!("Image {number} is {look}"))
        }));
        let events = self.shot.events.iter().filter(|event| (-0.1..0.5).contains(&(self.time - event.time)));
        lines.extend(events.map(|event| sentence(&capital(event.what.trim()))));
        // What the guide hides is what this picture is for.
        let hidden = scene.blurs.iter().filter(|blur| (blur.start - 0.1..=blur.end + 0.1).contains(&self.time));
        let hidden = hidden.filter(|blur| blur.films(Some(&self.shot.id)));
        let hidden = hidden.filter(|blur| blur.amount > 0.0 && !blur.does.trim().is_empty());
        lines.extend(hidden.map(|blur| sentence(&capital(blur.does.trim()))));
        lines.join(" ")
    }

    /// Everybody from left to right, and the things that move by themselves.
    fn people(&self, all: &[Seen]) -> String {
        let bodies = bodies(self.stage, self.shot, self.time);
        let size = |id: &str| bodies.iter().find(|body| body.name == id).map_or_else(String::new, large);
        let people = all.iter().filter(|one| one.person).map(|one| self.person(one, &size(&one.name)));
        let things = self.stage.scene().props.iter().filter(|prop| prop.does.is_some() && prop.look.is_some());
        let things = things.filter_map(|prop| {
            let one = all.iter().find(|one| one.name == prop.id && one.shown > 0.05)?;
            let look = capital(prop.look.as_deref()?.trim().trim_end_matches('.'));
            let does = prop.does.as_deref()?;
            Some(sentence(&format!("{}: {look}. The {} {does}", side(one.across), plain(&prop.id))))
        });
        people.chain(things).collect::<Vec<_>>().join("\n")
    }

    fn person(&self, one: &Seen, size: &str) -> String {
        let scene = self.stage.scene();
        let name = named(&one.name);
        let who = scene.cast.iter().find(|person| person.id == one.name);
        let number = who.map_or(0, |person| person.worn_at(self.time).number);
        let own = if number == 0 { Of::One(&one.name) } else { Of::Outfit(&one.name, number) };
        let images = match (self.image(own), self.image(Of::Face(&one.name))) {
            (Some(whole), Some(face)) => format!(" of image {whole}, with the face of image {face}"),
            (Some(image), None) | (None, Some(image)) => format!(" of image {image}"),
            (None, None) => String::new(),
        };
        let look = who
            // Somebody in the middle of a change gets both, further on.
            .filter(|person| person.changing(self.time).is_none())
            .and_then(|person| person.worn_at(self.time).look)
            .map_or_else(String::new, |look| format!(", {}", article(look.trim().trim_end_matches('.'))));
        let way = facing(one);
        let head = format!("{}: {name}{images}{look}{way}{size}.", side(one.across));
        let does = self.does(&one.name);
        let does = if does.is_empty() { String::new() } else { format!(" {name} {}", sentence(&does.join(", "))) };
        head + &does + &who.map_or_else(String::new, |person| self.changing(person))
    }

    /// Whoever is large in a hard moment, while the scene only says that they run. A model paints a tidy jog.
    fn unsaid(&self, all: &[Seen]) -> Vec<String> {
        if !lively(self.stage.scene(), self.time) {
            return Vec::new();
        }
        let people = all.iter().filter(|one| one.person && one.tall > LARGE && one.shown > 0.3);
        let plain = people.filter(|one| self.does(&one.name).iter().all(|does| goes_only(does)));
        plain
            .map(|one| {
                format!(
                    "nothing says what the body of {} does here but go on, so it comes out as a tidy jog. Write an `act` for \
                     this second: which foot has hold, what the arms do, what pulls or pushes the body",
                    named(&one.name)
                )
            })
            .collect()
    }

    /// Both outfits of somebody who is in the middle of a change.
    fn changing(&self, person: &Performer) -> String {
        let Some(change) = person.changing(self.time) else { return String::new() };
        let told = |worn: Worn<'_>| {
            let of = if worn.number == 0 { Of::One(&person.id) } else { Of::Outfit(&person.id, worn.number) };
            let image = self.image(of).map(|number| format!("image {number}"));
            let look = worn.look.map(short);
            [look, image].into_iter().flatten().collect::<Vec<_>>().join(", ")
        };
        let from = change.from.map_or_else(String::new, told);
        format!(
            " {}",
            halfway(
                &format!("The clothes of {}", named(&person.id)),
                &from,
                &told(change.to),
                change.share,
                change.how
            )
        )
    }

    /// The place of this moment, and the one that it comes from while both are there.
    fn scenery(&self) -> Vec<String> {
        let scene = self.stage.scene();
        let told = |one: &Scenery| {
            let index = scene.scenery.iter().position(|other| other == one);
            let image = index.and_then(|index| self.image(Of::Scenery(index))).map(|number| format!("image {number}"));
            let sky = index.and_then(|index| self.image(Of::Above(index)));
            let sky = sky.map(|number| format!("under the sky of image {number}"));
            [one.look.as_deref().map(short), image, sky].into_iter().flatten().collect::<Vec<_>>().join(", ")
        };
        if let Some(change) = scene.moving_on(self.time) {
            let from = change.from.map_or_else(String::new, told);
            return vec![halfway("The place", &from, &told(change.to), change.share, change.how)];
        }
        let here = scene.scenery_at(self.time).map(told).filter(|told| !told.is_empty());
        here.map(|told| sentence(&format!("The place: {told}"))).into_iter().collect()
    }

    /// What somebody is in the middle of, with what matters most first.
    fn does(&self, id: &str) -> Vec<String> {
        let name = named(id);
        let now = |start: f32, end: f32| (start - 0.05..=end + 0.3).contains(&self.time);
        let mut all: Vec<_> = deeds(self.stage, self.shot)
            .into_iter()
            // Who holds what is asked below, for this very moment.
            .filter(|deed| !deed.does.starts_with("changes into "))
            .filter(|deed| deed.who == name && !deed.does.starts_with("holds the ") && deed.start <= self.time + 0.05)
            .collect();
        // Eyes stay where they went last, also when that was a place without a name.
        let actions =
            self.stage.scene().cast.iter().filter(|person| person.id == id).flat_map(|person| &person.actions);
        let last = actions.filter(|action| matches!(action, Action::Look { .. })).map(|action| action.time().0);
        let last = last.filter(|start| *start <= self.time + 0.05).fold(f32::NEG_INFINITY, f32::max);
        let eyes = |does: &str| does.starts_with("looks ") || does.starts_with("glances ");
        all.retain(|deed| match deed.end {
            Some(end) => now(deed.start, end),
            None if eyes(&deed.does) => (deed.start - last).abs() < 0.01,
            None => true,
        });
        // An act says what the whole body does. The walk and the crouch under it are the plan's.
        if all.iter().any(|deed| deed.weight >= MINE && deed.line.is_none()) {
            all.retain(|deed| deed.weight >= MINE || eyes(&deed.does));
        }
        all.sort_by_key(|deed| std::cmp::Reverse(deed.weight));
        let spoken = |deed: &crate::Deed| deed.line.is_some() || deed.does == "is still speaking";
        let does = |deed: &crate::Deed| midair(&deed.does, self.time - deed.start).unwrap_or_else(|| deed.does.clone());
        let mut told: Vec<String> =
            all.iter().map(|deed| if spoken(deed) { "is speaking".to_owned() } else { does(deed) }).collect();
        told.dedup();
        told.truncate(DOES);
        let held = self.stage.held().filter(|held| held.who == id && now(held.start, held.end - 0.3));
        for prop in held.map(|held| plain(held.prop)) {
            if !told.iter().any(|does| does.contains(&prop)) {
                told.push(format!("holds the {prop}"));
            }
        }
        told
    }
}

fn goes_only(does: &str) -> bool {
    ["runs", "walks", "still ", "takes the corner", "looks ", "glances ", "strolls"]
        .iter()
        .any(|word| does.starts_with(word))
}

/// Which way somebody faces. A soft shape does not show it, and an image model then picks one.
fn facing(one: &Seen) -> String {
    let Some(way) = one.way() else { return ", the head outside the picture or hidden".to_owned() };
    let edge = match one.turned {
        Some(turned) if (25.0..155.0).contains(&turned) => ", turned to the left edge of the picture",
        Some(turned) if (25.0..155.0).contains(&-turned) => ", turned to the right edge of the picture",
        _ => "",
    };
    format!(", {way}{edge}")
}

const fn side(across: f32) -> &'static str {
    match across {
        across if across < -0.2 => "On the left",
        across if across > 0.2 => "On the right",
        _ => "In the middle",
    }
}

/// How much of the picture a body takes. An image model that is not told makes people larger than the plan has them.
fn large(body: &Body) -> String {
    let tall = body.frame.tall() * 100.0;
    let cut = match (body.frame.top < 0.01, body.frame.bottom > 0.99) {
        (true, true) => return ", cut off by the top and the bottom of the picture".to_owned(),
        (true, false) => ", cut off by the top edge",
        (false, true) => ", cut off by the bottom edge",
        (false, false) => "",
    };
    format!(", {tall:.0}% as tall as the picture{cut}")
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Scene, from_json};

    use super::{lively, paint};
    use crate::NANO_BANANA_3;

    fn letter() -> Scene {
        from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn a_picture_has_the_plan_the_people_in_it_and_their_moment() {
        let mut scene = letter();
        (scene.cast[0].image, scene.cast[0].face) = (Some("wren.png".to_owned()), Some("wren-face.png".to_owned()));
        let shot = scene.shots.iter().find(|shot| shot.id == "blow").unwrap().clone();
        let blow = shot.from + 0.5 * shot.seconds;
        let request = paint(&scene, &shot, blow, &NANO_BANANA_3, true, &[]).unwrap();
        let files: Vec<&str> = request.medias.iter().map(|media| media.file.as_str()).collect();
        assert_eq!(files, ["plan.png", "wren.png", "wren-face.png"]);
        for told in ["Wren of image 2, with the face of image 3", "Osric", "% as tall as the picture", "soft shapes"] {
            assert!(request.prompt.contains(told), "{told}\n{}", request.prompt);
        }
    }

    #[test]
    fn the_words_never_name_blur() {
        let mut scene = letter();
        scene.look = Some("A dark hall, motion blur on every hand, candle light. Bokeh in the windows.".to_owned());
        let request = paint(&scene, &scene.shots[0], scene.shots[0].from + 1.0, &NANO_BANANA_3, false, &[]).unwrap();
        assert!(request.prompt.contains("A dark hall, candle light."), "{}", request.prompt);
        assert_eq!(request.left_out, ["motion blur on every hand", "Bokeh in the windows"]);
    }

    #[test]
    fn a_talk_gets_a_sharp_plan_and_a_blow_a_soft_one() {
        let scene = letter();
        let blow = scene.shots.iter().find(|shot| shot.id == "blow").unwrap();
        assert!(!lively(&scene, 1.0) || scene.shots[0].from > 1.0);
        assert!((0_u8..20).any(|step| lively(&scene, blow.seconds.mul_add(f32::from(step) / 20.0, blow.from))));
    }
}
