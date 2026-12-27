//! What a video model needs to film a scene: the request, and the words that go with the guide film.
//!
//! The guide says where everybody is and what the camera does. The words say who they are and how
//! they act. Both come from the same scene and cannot disagree.

mod around;
mod camera;
mod cold;
mod crisp;
mod deed;
mod deeds;
mod direction;
mod ending;
mod falls;
mod fit;
mod flow;
mod frames;
mod grips;
mod limits;
mod models;
mod moments;
mod order;
mod paint;
mod part;
mod phrases;
mod prompt;
mod ready;
mod review;
mod room;
mod setting;
mod soft;
mod stand;
mod trim;
mod turning;
mod voices;
mod words;

pub use around::Thing;
pub use cold::{VERDICT, boxes, closely, cold};
pub use deed::{Craft, Deed};
pub use deeds::{deeds, handled, thing};
pub use fit::{Found, Judged, Pair, Wrong, found, shape};
pub use flow::{Flow, flow};
pub use models::{Habit, IMAGES, Image, NANO_BANANA_3, SEEDANCE_2_5, VIDEOS, Video};
pub use order::{After, Like, Turn, order};
pub use paint::{PLAN, Painting, lively, paint};
pub use part::{full, part, shared, takes};
pub use prompt::{Words, shots};
pub use ready::ready;
pub use review::{Cut, Look, Questions, Review, review};
pub use stand::Stood;
pub use voices::{Recorded, recorded};
pub use words::{clock, named, sentence};

use block_in_draw::Guide;
use block_in_schema::Scene;
use serde::Serialize;

/// Everything but the pictures and the film.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    pub request: Request,
    /// What the scene does not say, so that the model will make it up.
    pub unsaid: Vec<String>,
    /// What the words had no room for.
    pub left_out: Vec<String>,
}

/// The settings of one generation. A path stands where the service wants an uploaded file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Request {
    pub model: &'static str,
    pub mode: &'static str,
    pub duration: u16,
    pub aspect_ratio: &'static str,
    pub resolution: &'static str,
    pub prompt: String,
    pub medias: Vec<Media>,
}

/// One file that goes with the request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Media {
    pub role: &'static str,
    /// The film in the pack, or a picture by its path from the scene file.
    pub file: String,
    /// What the service calls the file, once it is there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

impl Media {
    pub(crate) fn new(role: &'static str, file: &str) -> Self {
        Self { role, file: file.to_owned(), id: None }
    }
}

/// The name of the clay film in a pack.
pub const FILM: &str = "clay.mp4";

/// The words that go with the guide, as many as this model plays.
pub fn write(scene: &Scene, guide: Guide, model: &Video) -> Words {
    prompt::prompt(scene, &pictures(scene), guide, model.words)
}

/// The same for the model that is taken when nobody names one.
pub fn prompt(scene: &Scene, guide: Guide) -> String {
    write(scene, guide, &SEEDANCE_2_5).text
}

/// Makes the request, or says everything that the model would refuse.
///
/// `frames` are finished key frames, each with its second of the film. One at the very start or the very end is the frame that
/// the film begins or ends on, so that the takes before and after it join there.
pub fn pack(scene: &Scene, guide: Guide, model: &Video, frames: &[(f32, String)]) -> Result<Pack, Vec<String>> {
    let pictures = pictures(scene);
    let (duration, aspect_ratio) = model.fit(scene, pictures.len() + frames.len())?;
    let words = write(scene, guide, model);
    let (ends, frames) = frames::ends(frames, part::long(scene));
    let told = [frames::between(pictures.len(), &frames), frames::told(&ends)];
    let told = told.into_iter().flatten().collect::<Vec<_>>().join(" ");
    let text = if told.is_empty() { words.text } else { words.text.replacen("\n\n", &format!("\n\n{told}\n\n"), 1) };
    let voices: Vec<Media> = recorded(scene).iter().map(|one| Media::new(voices::ROLE, one.file)).collect();
    if voices.len() > model.recordings {
        let many = voices.len();
        return Err(vec![format!("the scene has {many} recorded lines. The model takes {}", model.recordings)]);
    }
    let film = Media::new("video_references", FILM);
    let images = pictures.iter().map(|(_, file)| Media::new("image_references", file));
    let frames = frames.iter().map(|(_, file)| Media::new("image_references", file));
    let request = Request {
        model: model.id,
        mode: "omni_reference",
        duration,
        aspect_ratio,
        resolution: model.first,
        prompt: text,
        medias: std::iter::once(film).chain(images).chain(frames).chain(ends).chain(voices).collect(),
    };
    Ok(Pack { request, unsaid: unsaid(scene), left_out: words.left_out })
}

/// What a picture shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Of<'a> {
    Place,
    Sky,
    /// The face of a person whose other picture shows all of them.
    Face(&'a str),
    /// A person or a prop.
    One(&'a str),
    /// Somebody in the clothes that they come to wear, by the number of the outfit from 1 on.
    Outfit(&'a str, usize),
    /// One of the places that the scene goes through, from 0 on.
    Scenery(usize),
    /// The sky over that place.
    Above(usize),
    /// The place from the camera of a shot.
    Shot(&'a str),
}

/// What each picture shows, and its path. The order is the one in the request.
fn pictures(scene: &Scene) -> Vec<(Of<'_>, &str)> {
    let cast = scene.cast.iter().flat_map(|person| {
        let of = person.id.as_str();
        let first = [(Of::One(of), person.image.as_deref()), (Of::Face(of), person.face.as_deref())];
        first.into_iter().chain(person.worn().skip(1).map(move |worn| (Of::Outfit(of, worn.number), worn.image)))
    });
    let props = scene.props.iter().map(|prop| (Of::One(prop.id.as_str()), prop.image.as_deref()));
    let shots = scene.shots.iter().map(|shot| (Of::Shot(shot.id.as_str()), shot.image.as_deref()));
    let places =
        scene.scenery.iter().enumerate().flat_map(|(index, one)| {
            [(Of::Scenery(index), one.image.as_deref()), (Of::Above(index), one.sky.as_deref())]
        });
    let all = cast
        .chain(props)
        .chain(places)
        .chain([(Of::Place, scene.image.as_deref()), (Of::Sky, scene.sky.as_deref())])
        .chain(shots);
    all.filter_map(|(of, image)| Some((of, image?))).collect()
}

fn unsaid(scene: &Scene) -> Vec<String> {
    let mut unsaid = Vec::new();
    if scene.look.is_none() && scene.image.is_none() && scene.scenery.is_empty() {
        unsaid.push("the scene has no \"look\" and no \"image\": the place, the light and the style".to_owned());
    }
    for person in scene.cast.iter().filter(|person| person.look.is_none() && person.image.is_none()) {
        unsaid.push(format!("{} has no \"look\" and no \"image\": face and clothes", person.id));
    }
    let bare = |look: &Option<String>, image: &Option<String>| look.is_none() && image.is_none();
    for person in &scene.cast {
        for one in person.outfits.iter().filter(|one| bare(&one.look, &one.image)) {
            unsaid.push(format!("{} changes clothes at {} s, and nothing says into what", person.id, one.start));
        }
    }
    for one in scene.scenery.iter().filter(|one| bare(&one.look, &one.image)) {
        unsaid.push(format!("the place from {} s on has no \"look\" and no \"image\"", one.start));
    }
    unsaid
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Colour, Form, Scene, Shape, Side, Size, from_json};

    use block_in_draw::Guide;

    use super::{SEEDANCE_2_5, pack};

    fn gate() -> Scene {
        from_json(&std::fs::read("../../../../../examples/gate.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn the_example_fits_the_model() {
        let pack = pack(&gate(), Guide::Plain, &SEEDANCE_2_5, &[]).unwrap();
        assert_eq!((pack.request.duration, pack.request.aspect_ratio), (14, "21:9"));
        assert_eq!(pack.unsaid, Vec::<String>::new());
        assert!(pack.request.prompt.contains("The red solid stands in for Mara"), "{}", pack.request.prompt);
        assert!(pack.request.prompt.contains("SHOT 2, 7.5 to 10 seconds. "), "{}", pack.request.prompt);
    }

    #[test]
    fn slow_motion_is_not_forbidden_where_a_shot_asks_for_it() {
        let mut scene = gate();
        assert!(pack(&scene, Guide::Plain, &SEEDANCE_2_5, &[]).unwrap().request.prompt.contains("no slow motion"));
        scene.shots[0].story = Some("In slow motion, the rain stands in the air".to_owned());
        assert!(!pack(&scene, Guide::Plain, &SEEDANCE_2_5, &[]).unwrap().request.prompt.contains("no slow motion"));
    }

    #[test]
    fn an_animal_is_a_solid_in_the_guide_and_moves_in_words() {
        let mut scene = gate();
        let mut wolf = scene.props[0].clone();
        (wolf.id, wolf.look, wolf.does) =
            ("wolf".to_owned(), Some("A grey wolf".to_owned()), Some("gallops".to_owned()));
        (wolf.on, wolf.moves, wolf.at, wolf.size) = (None, Vec::new(), scene.cast[0].at, [0.6, 1.4, 1.2]);
        wolf.guide = Some(vec![Form {
            at: [0.0; 2],
            lift: 0.0,
            size: wolf.size,
            shape: Shape::Ball,
            tilt: [0.0; 2],
            colour: None,
        }]);
        scene.props.push(wolf);
        let prompt = |guide| super::prompt(&scene, guide);
        let plain = prompt(Guide::Plain);
        assert!(plain.contains("a grey wolf, which gallops"), "{plain}");
        assert!(plain.contains("A plain solid shows where the wolf is"), "{plain}");
        assert!(!prompt(Guide::Jointed).contains("A plain solid shows"));
        scene.props.last_mut().unwrap().guide.as_mut().unwrap()[0].colour = Some(Colour([20, 20, 24]));
        let black = super::prompt(&scene, Guide::Plain);
        assert!(black.contains("where the wolf (the black solid) is"), "{black}");
    }

    #[test]
    fn a_close_up_says_who_is_who_and_a_hidden_door_is_not_named() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        scene.shots.retain(|shot| ["hand-over", "denies", "blow"].contains(&shot.id.as_str()));
        scene.shots[1].seconds = 2.6;
        let hands = &mut scene.shots[0];
        (hands.of, hands.over, hands.size) = ("letter".to_owned(), None, Size::Close);
        (hands.side, hands.lens) = (Side::Right, 85.0);
        scene.expect.clear();
        let prompt = pack(&scene, Guide::Jointed, &SEEDANCE_2_5, &[]).unwrap().request.prompt;
        assert!(prompt.contains("Osric is on the left and Wren on the right."), "{prompt}");
        let clothes = "The hands and sleeves of Osric are those of: A heavy man";
        assert_eq!(prompt.matches(clothes).count(), 1, "{prompt}");
        assert!(!prompt.contains("oak door"), "{prompt}");
    }

    #[test]
    fn the_room_and_the_letter_go_on_after_a_cut() {
        let mut scene = from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap();
        scene.shots.retain(|shot| ["hand-over", "denies"].contains(&shot.id.as_str()));
        (scene.shots[1].seconds, scene.shots[1].image) = (2.5, Some("denies.png".to_owned()));
        scene.expect.clear();
        let request = pack(&scene, Guide::Plain, &SEEDANCE_2_5, &[]).unwrap().request;
        for told in [
            "Image 1 is the same room from this camera",
            "smoke-stained plaster",
            "The red wax seal of the letter faces Osric, and the camera sees blank paper.",
        ] {
            assert!(request.prompt.contains(told), "{told}\n{}", request.prompt);
        }
        assert_eq!(request.medias.last().unwrap().file, "denies.png");
    }

    #[test]
    fn a_face_and_a_sky_are_named_beside_the_pictures_they_belong_to() {
        let mut scene = gate();
        let mara = scene.cast.iter_mut().find(|person| person.id == "mara").unwrap();
        (mara.image, mara.face) = (Some("mara.png".to_owned()), Some("mara-face.png".to_owned()));
        (scene.image, scene.sky) = (None, Some("sky.png".to_owned()));
        let request = pack(&scene, Guide::Plain, &SEEDANCE_2_5, &[]).unwrap().request;
        let at = |file: &str| request.medias.iter().position(|media| media.file == file).unwrap();
        let mara = format!("Mara is in image {}, with the face of image {}", at("mara.png"), at("mara-face.png"));
        assert!(request.prompt.contains(&mara), "{}", request.prompt);
        let sky = format!("Image {} is the sky", at("sky.png"));
        assert!(request.prompt.contains(&sky), "{}", request.prompt);
    }

    #[test]
    fn everything_the_model_refuses_is_said_at_once() {
        let mut scene = gate();
        scene.fps = 12;
        scene.picture = [500, 700];
        scene.shots.truncate(1);
        scene.shots[0].seconds = 3.4;
        let refused = pack(&scene, Guide::Plain, &SEEDANCE_2_5, &[]).unwrap_err();
        assert_eq!(refused.len(), 4, "{refused:?}");
    }
}
