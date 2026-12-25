//! What a video model needs to film a scene: the request, and the words that go with the guide film.
//!
//! The guide says where everybody is and what the camera does. The words say who they are and how
//! they act. Both come from the same scene and cannot disagree.

mod cold;
mod deed;
mod deeds;
mod fit;
mod limits;
mod models;
mod moments;
mod paint;
mod phrases;
mod prompt;
mod ready;
mod review;
mod room;
mod setting;
mod soft;
mod trim;
mod words;

pub use cold::cold;
pub use deed::{Craft, Deed};
pub use deeds::{deeds, handled, thing};
pub use fit::{Found, Judged, Pair, Wrong, found, shape};
pub use models::{Habit, IMAGES, Image, NANO_BANANA_3, SEEDANCE_2_5, VIDEOS, Video};
pub use paint::{PLAN, Painting, lively, paint};
pub use prompt::{Words, shots};
pub use ready::ready;
pub use review::{Cut, Look, Questions, Review, cuts, review};
pub use words::{clock, named, sentence};

use serde::Serialize;
use underpaint_draw::Guide;
use underpaint_schema::Scene;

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
pub fn pack(scene: &Scene, guide: Guide, model: &Video) -> Result<Pack, Vec<String>> {
    let pictures = pictures(scene);
    let (duration, aspect_ratio) = model.fit(scene, pictures.len())?;
    let words = write(scene, guide, model);
    let film = Media { role: "video_references", file: FILM.to_owned() };
    let images = pictures.iter().map(|(_, file)| Media { role: "image_references", file: (*file).to_owned() });
    let request = Request {
        model: model.id,
        mode: "omni_reference",
        duration,
        aspect_ratio,
        resolution: model.first,
        prompt: words.text,
        medias: std::iter::once(film).chain(images).collect(),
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
    /// The place from the camera of a shot.
    Shot(&'a str),
}

/// What each picture shows, and its path. The order is the one in the request.
fn pictures(scene: &Scene) -> Vec<(Of<'_>, &str)> {
    let cast = scene.cast.iter().flat_map(|person| {
        let of = person.id.as_str();
        [(Of::One(of), person.image.as_deref()), (Of::Face(of), person.face.as_deref())]
    });
    let props = scene.props.iter().map(|prop| (Of::One(prop.id.as_str()), prop.image.as_deref()));
    let shots = scene.shots.iter().map(|shot| (Of::Shot(shot.id.as_str()), shot.image.as_deref()));
    let all =
        cast.chain(props).chain([(Of::Place, scene.image.as_deref()), (Of::Sky, scene.sky.as_deref())]).chain(shots);
    all.filter_map(|(of, image)| Some((of, image?))).collect()
}

fn unsaid(scene: &Scene) -> Vec<String> {
    let mut unsaid = Vec::new();
    if scene.look.is_none() && scene.image.is_none() {
        unsaid.push("the scene has no \"look\" and no \"image\": the place, the light and the style".to_owned());
    }
    for person in scene.cast.iter().filter(|person| person.look.is_none() && person.image.is_none()) {
        unsaid.push(format!("{} has no \"look\" and no \"image\": face and clothes", person.id));
    }
    unsaid
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Form, Scene, Shape, Side, Size, from_json};

    use underpaint_draw::Guide;

    use super::{SEEDANCE_2_5, pack};

    fn gate() -> Scene {
        from_json(&std::fs::read("../../../../../examples/gate.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn the_example_fits_the_model() {
        let pack = pack(&gate(), Guide::Plain, &SEEDANCE_2_5).unwrap();
        assert_eq!((pack.request.duration, pack.request.aspect_ratio), (14, "21:9"));
        assert_eq!(pack.unsaid, Vec::<String>::new());
        assert!(pack.request.prompt.contains("The red solid stands in for Mara"), "{}", pack.request.prompt);
        assert!(pack.request.prompt.contains("SHOT 2, 7.5 to 10 seconds. "), "{}", pack.request.prompt);
    }

    #[test]
    fn slow_motion_is_not_forbidden_where_a_shot_asks_for_it() {
        let mut scene = gate();
        assert!(pack(&scene, Guide::Plain, &SEEDANCE_2_5).unwrap().request.prompt.contains("no slow motion"));
        scene.shots[0].story = Some("In slow motion, the rain stands in the air".to_owned());
        assert!(!pack(&scene, Guide::Plain, &SEEDANCE_2_5).unwrap().request.prompt.contains("no slow motion"));
    }

    #[test]
    fn an_animal_is_a_solid_in_the_guide_and_moves_in_words() {
        let mut scene = gate();
        let mut wolf = scene.props[0].clone();
        (wolf.id, wolf.look, wolf.does) =
            ("wolf".to_owned(), Some("A grey wolf".to_owned()), Some("gallops".to_owned()));
        (wolf.on, wolf.moves, wolf.at, wolf.size) = (None, Vec::new(), scene.cast[0].at, [0.6, 1.4, 1.2]);
        wolf.guide = Some(vec![Form { at: [0.0; 2], lift: 0.0, size: wolf.size, shape: Shape::Ball, tilt: [0.0; 2] }]);
        scene.props.push(wolf);
        let prompt = |guide| super::prompt(&scene, guide);
        let plain = prompt(Guide::Plain);
        assert!(plain.contains("a grey wolf, which gallops"), "{plain}");
        assert!(plain.contains("A plain solid shows where the wolf is"), "{plain}");
        assert!(!prompt(Guide::Jointed).contains("A plain solid shows"));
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
        let prompt = pack(&scene, Guide::Jointed, &SEEDANCE_2_5).unwrap().request.prompt;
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
        let request = pack(&scene, Guide::Plain, &SEEDANCE_2_5).unwrap().request;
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
        let request = pack(&scene, Guide::Plain, &SEEDANCE_2_5).unwrap().request;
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
        let refused = pack(&scene, Guide::Plain, &SEEDANCE_2_5).unwrap_err();
        assert_eq!(refused.len(), 4, "{refused:?}");
    }
}
