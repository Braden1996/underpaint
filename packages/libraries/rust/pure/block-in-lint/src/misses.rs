//! A close call: something falls past somebody, near enough to frighten and far enough to live. When it does not, other
//! seconds for its cause are tried, and the one that works is named.

use block_in_motion::{Figure, Kind, Solid, Stage, weighed};
use block_in_schema::{Expect, Prop, Scene};

/// Looks in each second. A stone door goes 6 metres in one, and so 5 centimetres between two of them.
const RATE: f32 = 120.0;
/// Seconds between two tries, and how many are made on each side.
const TRY: f32 = 0.04;
const TRIES: u8 = 25;
/// The most seconds that are tried with everything in the scene.
const PROOFS: usize = 6;

/// The nearest that a thing comes to somebody while it moves, and when. Below 0 it hits them.
pub(crate) fn nearest(stage: &Stage<'_>, what: &str, who: &str) -> Option<(f32, f32)> {
    let scene = stage.scene();
    let index = scene.props.iter().position(|prop| prop.id == what)?;
    let person = scene.cast.iter().position(|person| person.id == who)?;
    let start = freed(scene, what).map_or(0.0, |(_, at)| at);
    let looks =
        (0_u16..).map(|look| f32::from(look) / RATE + start).take_while(|time| *time <= stage.end().min(start + 3.0));
    let gaps = looks.filter_map(|time| {
        let moment = stage.at(time);
        Some((gap(moment.people.get(person)?, moment.props.get(index)?), time))
    });
    let nearest = gaps.min_by(|a, b| a.0.total_cmp(&b.0));
    // What the solver counts as a blow would be heard and told as one, so it is no miss.
    let blows = stage.impacts();
    let blow = blows.iter().find(|hit| hit.kind == Kind::Hit && hit.what == what && hit.with == who);
    nearest.map(|(gap, time)| blow.map_or((gap, time), |hit| (gap.min(0.0), hit.start)))
}

/// Metres between the skin of a body and a thing.
fn gap(figure: &Figure, solid: &Solid) -> f32 {
    let places = figure.bones.iter().flat_map(|bone| {
        [0.0, 0.33, 0.66, 1.0].map(|share| {
            let thick = bone.from_radius + (bone.to_radius - bone.from_radius) * share;
            let out = solid.local(bone.from.lerp(bone.to, share)).abs() - solid.size / 2.0;
            // Outside it is the way to the surface, and inside it how deep it is.
            out.max(glam::Vec3::ZERO).length() + out.max_element().min(0.0) - thick
        })
    });
    places.fold(f32::INFINITY, f32::min)
}

pub(crate) fn freed<'a>(scene: &'a Scene, what: &str) -> Option<(&'a str, f32)> {
    let until = scene.props.iter().find(|prop| prop.id == what)?.body.as_ref()?.until.as_deref()?;
    scene.causes.iter().find(|cause| cause.id == until).map(|cause| (until, cause.at))
}

/// What is wrong with a close call, as a measure and its words, and what settles it.
pub(crate) fn judge(stage: &Stage<'_>, expect: &Expect) -> Option<(f32, f32, String, String)> {
    let Expect::Misses { what, who, least, most } = expect else { return None };
    let (gap, time) = nearest(stage, what, who)?;
    if (*least..=*most).contains(&gap) {
        return None;
    }
    let (limit, message) = if gap <= 0.0 {
        (*least, format!("\"{what}\" hits {who} at {time:.2} s"))
    } else if gap < *least {
        (*least, format!("\"{what}\" passes {who} by {gap:.2} m at {time:.2} s, which is too near"))
    } else {
        (*most, format!("\"{what}\" passes {who} by {gap:.2} m, so nobody is afraid for them"))
    };
    let fix = better(stage.scene(), what, who, [*least, *most]).unwrap_or_else(|| {
        format!(
            "give {who} another way or another second: no other second for \"{what}\" within 1 s of this one was found"
        )
    });
    Some((gap, limit, message, fix))
}

/// The second for the cause that is nearest to the one in the scene and works. It is looked for without the other heavy
/// things, which is quick, and then tried with all of them, because a table may stand in the way.
fn better(scene: &Scene, what: &str, who: &str, wanted: [f32; 2]) -> Option<String> {
    let (cause, at) = freed(scene, what)?;
    let mut small = scene.clone();
    let other = |prop: &Prop| weighed(scene, prop).is_some_and(|whole| whole.id != what);
    small.props = scene.props.iter().filter(|prop| !other(prop)).cloned().collect();
    small.expect.clear();
    let mut whole = scene.clone();
    whole.expect.clear();
    let gap = |scene: &mut Scene, at: f32| {
        scene.causes.iter_mut().filter(|one| one.id == cause).for_each(|one| one.at = at);
        let (gap, _) = nearest(&Stage::new(scene), what, who)?;
        (wanted[0]..=wanted[1]).contains(&gap).then_some(gap)
    };
    let tries = (1..=TRIES).flat_map(|step| [f32::from(step) * TRY, -f32::from(step) * TRY]);
    let mut seconds = tries.map(|later| at + later).filter(|at| *at >= 0.0).filter(|at| {
        for (shot, full) in small.shots.iter_mut().zip(&scene.shots) {
            shot.seconds = full.seconds.min((at + 3.0 - shot.from).max(0.1));
        }
        gap(&mut small, *at).is_some()
    });
    // A whole house takes a second or so each time.
    let found = seconds.by_ref().take(PROOFS).find_map(|at| Some((at, gap(&mut whole, at)?)));
    found
        .map(|(at, gap)| format!("move the cause \"{cause}\" to {at:.2} s: \"{what}\" then passes {who} by {gap:.2} m"))
}

#[cfg(test)]
mod tests {
    use block_in_schema::{Body, Scene, from_json};

    use crate::{Rule, lint};

    fn scene(at: f32) -> Scene {
        let text = format!(
            r#"{{ "version": 1, "id": "slab", "fps": 24,
            "props": [ {{ "id": "slab", "at": [0, 8], "lift": 2.6, "size": [2.6, 0.3, 2.4], "material": "stone",
                "body": {{ "until": "kick", "joint": {{ "kind": "rail", "along": [0, 0, 1] }} }} }} ],
            "causes": [ {{ "id": "kick", "at": {at}, "does": "the wedge flies out" }} ],
            "cast": [ {{ "id": "red", "height": 1.7, "at": [0, 0], "facing": 0, "actions": [
                {{ "kind": "walk", "to": [0, 14], "pace": "run", "start": 0.5, "end": 3.5 }} ] }} ],
            "shots": [ {{ "id": "all", "from": 0, "seconds": 5, "of": "red", "size": "wide", "lens": 24 }} ],
            "expect": [ {{ "kind": "misses", "what": "slab", "who": "red", "least": 0.05, "most": 0.4 }} ] }}"#
        );
        from_json(text.as_bytes()).unwrap()
    }

    #[test]
    fn a_close_call_is_measured_and_the_second_that_works_is_named() {
        for at in [1.7, 2.6] {
            let wrong = scene(at);
            let found = lint(&wrong).into_iter().find(|one| one.rule == Rule::Unmet).unwrap();
            let words = found.fix.strip_prefix("move the cause \"kick\" to ").unwrap_or_else(|| panic!("{found:?}"));
            let better: f32 = words.split(' ').next().unwrap().parse().unwrap();
            assert!(lint(&scene(better)).iter().all(|one| one.rule != Rule::Unmet), "{better}");
        }
    }

    #[test]
    fn a_second_that_works_only_without_the_table_below_is_not_named() {
        let mut blocked = scene(1.7);
        let mut table = blocked.props[0].clone();
        (table.id, table.lift, table.size) = ("table".to_owned(), 0.0, [2.6, 0.3, 2.5]);
        table.body = Some(Body { weight: Some(4000.0), until: None, joint: None, ..table.body.unwrap() });
        blocked.props.push(table);
        let found = lint(&blocked).into_iter().find(|one| one.rule == Rule::Unmet).unwrap();
        assert!(!found.fix.starts_with("move the cause"), "{found:?}");
    }
}
