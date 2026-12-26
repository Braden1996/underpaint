//! Bodies stay out of furniture and walls, also when somebody falls, sits or turns.

use block_in_motion::{Bone, Figure, Part, Solid, Stage};
use block_in_schema::{Action, Performer};

use crate::{Finding, Rule, Severity};

/// How far a body may sink into a prop, in metres. Cloth and flesh give way by a few centimetres.
const DEEP: f32 = 0.06;
/// How many moments of each second are looked at.
const RATE: f32 = 8.0;

/// The deepest that somebody is in one prop, and when.
struct Clip {
    prop: String,
    deep: f32,
    first: f32,
}

/// `walks` is what the rules for walks have found, so that no fault is told twice.
pub(crate) fn check(stage: &Stage<'_>, walks: &[Finding]) -> Vec<Finding> {
    let scene = stage.scene();
    let mut worst: Vec<Vec<Clip>> = scene.cast.iter().map(|_| Vec::new()).collect();
    // A thing that somebody holds, sits on or opens is touched on purpose.
    let touched: Vec<Vec<&str>> = scene.cast.iter().map(handled).collect();
    let end = stage.end();
    for time in (0_u16..).map(|step| f32::from(step) / RATE).take_while(|time| *time <= end) {
        let moment = stage.at(time);
        let rafts = scene.cast.iter().map(|person| {
            let raft = moment.props.iter().find(|prop| Some(&prop.id) == person.on.as_ref())?;
            Some(raft.root.as_deref().unwrap_or(&raft.id))
        });
        for (((figure, clips), touched), raft) in moment.people.iter().zip(&mut worst).zip(&touched).zip(rafts) {
            // What somebody wears or rides is as near as it is meant to be.
            let own = |prop: &Solid| prop.belongs(&figure.id) || raft.is_some_and(|raft| prop.belongs(raft));
            for (prop, plan) in moment.props.iter().zip(&scene.props) {
                // Sparks and threads of light are no bodies.
                let light = plan.glow.is_some_and(|glow| glow.reach <= 0.0);
                // The solver keeps loose things and people apart, and pushes what they run into.
                let loose = block_in_motion::weighed(scene, plan)
                    .is_some_and(|whole| whole.body.as_ref().is_some_and(|body| body.joint.is_none()));
                if light || loose || prop.open() || own(prop) {
                    continue;
                }
                let whole = prop.root.as_deref().unwrap_or(&prop.id);
                if touched.contains(&prop.id.as_str()) || stage.held().any(|held| held.prop == whole) {
                    continue;
                }
                let deep = depth(figure, prop);
                if deep <= DEEP {
                    continue;
                }
                match clips.iter_mut().find(|clip| clip.prop == prop.id) {
                    Some(clip) => clip.deep = clip.deep.max(deep),
                    None => clips.push(Clip { prop: prop.id.clone(), deep, first: time }),
                }
            }
        }
    }
    let known = |person: &Performer, clip: &Clip| {
        let name = format!("\"{}\"", clip.prop);
        walks.iter().any(|walk| walk.rule == Rule::WalkThrough && walk.who == person.id && walk.message.contains(&name))
    };
    let people = scene.cast.iter().zip(worst);
    let clips = people.flat_map(|(person, clips)| clips.into_iter().map(move |clip| (person, clip)));
    clips.filter(|(person, clip)| !known(person, clip)).map(|(person, clip)| finding(person, &clip)).collect()
}

fn handled(person: &Performer) -> Vec<&str> {
    person
        .actions
        .iter()
        .filter_map(|action| match action {
            Action::Pose { on: Some(prop), .. } | Action::Open { prop, .. } => Some(prop.as_str()),
            Action::Pose { on: None, .. }
            | Action::Walk { .. }
            | Action::Stunt { .. }
            | Action::Look { .. }
            | Action::Turn { .. }
            | Action::Hold { .. }
            | Action::Reach { .. }
            | Action::Give { .. }
            | Action::Strike { .. }
            | Action::Say { .. }
            | Action::Change { .. }
            | Action::Act { .. } => None,
        })
        .collect()
}

/// How far the middle of the body or a leg is inside a prop. Arms go over and round things.
fn depth(figure: &Figure, prop: &Solid) -> f32 {
    let body = |bone: &&Bone| matches!(bone.part, Part::Trunk | Part::Head | Part::Thigh | Part::Shin);
    let places = figure.bones.iter().filter(body).flat_map(|bone| {
        [0.0, 0.25, 0.5, 0.75, 1.0].map(|share| {
            let thick = bone.from_radius + (bone.to_radius - bone.from_radius) * share;
            thick - (prop.local(bone.from.lerp(bone.to, share)).abs() - prop.size / 2.0).max_element()
        })
    });
    places.fold(0.0, f32::max)
}

fn finding(person: &Performer, clip: &Clip) -> Finding {
    Finding {
        rule: Rule::InsideProp,
        severity: Severity::Error,
        who: person.id.clone(),
        at: clip.first,
        measured: Some(clip.deep),
        limit: Some(DEEP),
        message: format!("the body of {} is {:.2} m inside \"{}\"", person.id, clip.deep, clip.prop),
        fix: format!("move \"{}\", or have {} stand, turn or fall farther from it", clip.prop, person.id),
    }
}
