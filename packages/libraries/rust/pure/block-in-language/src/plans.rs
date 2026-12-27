//! Bounded local changes. The acting, scene clock, other views and all authored commitments survive.
use std::collections::BTreeSet;

use block_in_facts::occurrences;
use block_in_schema::{
    Angle, Attention, Beat, CameraBase, CameraMotion, CameraRig, Expect, Move, Operator, Purpose, Rhythm, Scene, Shot,
    Side, Size, Viewpoint,
};

pub(super) struct Plan {
    pub family: &'static str,
    pub gain: &'static str,
    pub cost: String,
    pub scene: Scene,
}

impl Plan {
    pub(super) fn new(scene: Scene, family: &'static str, gain: &'static str, cost: impl Into<String>) -> Self {
        Self { family, gain, cost: cost.into(), scene }
    }
}

pub(super) fn locked(shot: &mut Shot) {
    shot.moves.clear();
    shot.operator = Operator::Locked;
}

pub(super) fn group(mut shot: Shot, listener: &str) -> Shot {
    shot.over = None;
    shot.toward = None;
    shot.size = Size::Full;
    shot.side = Side::Front;
    shot.angle = Angle::EyeLevel;
    shot.rig = Some(CameraRig {
        base: CameraBase::Group { targets: vec![listener.to_owned()], margin: 0.08, headroom: 0.0, screen: [0.5, 0.5] },
        cues: vec![],
        clock: None,
    });
    shot
}

fn action_views(still: &Shot, b: &Beat, offer: &mut impl FnMut(Shot, &'static str, &'static str, &'static str)) {
    if b.preferences.attention == Some(Attention::Action)
        && let Some(name) = &b.subject
    {
        let action = Shot { of: name.clone(), over: None, toward: None, size: Size::Wide, ..still.clone() };
        offer(action.clone(), "spatial", "Leave room to see the physical action.", "Facial detail may be smaller.");
        if let Some(listener) = &b.listener {
            offer(
                group(action, listener),
                "shared",
                "Keep both participants in frame.",
                "The view may move with them.",
            );
        }
    }
}

fn variations(scene: &Scene, index: usize, b: &Beat, deep: bool) -> Vec<Plan> {
    let shot = &scene.shots[index];
    let mut plans = vec![];
    let mut offer = |view: Shot, id, gain, cost| {
        if *shot != view {
            let mut trial = scene.clone();
            trial.shots[index] = view;
            plans.push(Plan::new(trial, id, gain, cost));
        }
    };
    let mut still = shot.clone();
    locked(&mut still);
    action_views(&still, b, &mut offer);
    offer(
        still.clone(),
        "locked",
        "Keep the camera fixed while the performance changes.",
        "The camera cannot reframe a moving subject.",
    );
    if deep || b.preferences.motion == Some(CameraMotion::Follow) || b.purpose == Some(Purpose::Pursuit) {
        let mut follow = still.clone();
        follow.operator = Operator::Dolly;
        offer(
            follow.clone(),
            "follow",
            "Travel with the subject.",
            "Movement may draw attention away from the background.",
        );
        if b.purpose == Some(Purpose::Pursuit) {
            follow.moves.push(Move::Lead);
            offer(follow, "lead", "See the runner from ahead through the turn.", "The runner can mask the pursuit.");
        }
    }
    let Some(name) = &b.subject else {
        return plans;
    };
    if name != &shot.of {
        still.of.clone_from(name);
        still.over = None;
        still.toward = None;
        still.side = Side::Front;
    }
    if scene.props.iter().any(|p| &p.id == name) {
        still.size = Size::Close;
        offer(still, "detail", "Give the detail more space.", "Less of the surroundings will be visible.");
        return plans;
    }
    let mut single = still.clone();
    single.over = None;
    single.size = Size::MediumClose;
    single.side = match shot.side {
        Side::Left | Side::FrontLeft | Side::BackLeft => Side::FrontLeft,
        Side::Right | Side::FrontRight | Side::BackRight => Side::FrontRight,
        Side::Front | Side::Behind => Side::Front,
    };
    single.toward = b.listener.clone().or(single.toward);
    offer(single, "single", "Give one person the frame for the response.", "The other reaction may be lost.");
    if let Some(listener) = &b.listener {
        if deep || b.preferences.viewpoint == Some(Viewpoint::Shared) {
            offer(
                group(still.clone(), listener),
                "shared",
                "Keep both participants in view through the exchange.",
                "Leaving space for both can make each expression smaller.",
            );
        }
        let mut pair = still.clone();
        pair.toward = Some(listener.clone());
        pair.over = None;
        pair.size = Size::MediumFull;
        let first =
            if matches!(shot.side, Side::Left | Side::FrontLeft | Side::BackLeft) { Side::Left } else { Side::Right };
        for side in [first, Side::Left, Side::Right] {
            pair.side = side;
            offer(
                pair.clone(),
                "shared",
                "See both participants during the exchange.",
                "Facial detail may be smaller.",
            );
            if !deep {
                break;
            }
        }
    }
    if deep {
        still.size = Size::Wide;
        still.over = None;
        offer(still, "spatial", "Show where the action is happening.", "A subtle expression can be harder to read.");
    }
    plans
}

/// The search and the native verifier must protect the same shot commitments.
pub fn recut_constraint(scene: &Scene, shot: &Shot) -> Option<&'static str> {
    let refers = |name: Option<&str>| name == Some(shot.id.as_str());
    if !shot.automatic() {
        Some("a rig or explicit path")
    } else if shot.image.is_some() {
        Some("a painted plate")
    } else if !shot.allow.is_empty() {
        Some("a deliberate exception")
    } else if shot.story.is_some() {
        Some("story text")
    } else if !shot.events.is_empty() {
        Some("timed events")
    } else if !shot.without.is_empty() {
        Some("removed props")
    } else if scene.guide.iter().any(|g| refers(g.shot.as_deref())) {
        Some("a shot-specific guide")
    } else if scene.blurs.iter().any(|g| refers(g.shot.as_deref())) {
        Some("a shot-specific blur")
    } else if scene.expect.iter().any(|e| refers(e.shot()) && !matches!(e, Expect::ShowsFace { .. })) {
        Some("a shot-specific expectation")
    } else {
        None
    }
}

/// Merge contiguous shots or shift a cut to a beat edge, keeping all material on the performance clock.
/// Use bounded subsets of the original joins, longest uninterrupted route first.
fn routes(scene: &Scene, start: usize, stop: usize, beat: &Beat, notes: &mut Vec<String>) -> Vec<Plan> {
    let shots = &scene.shots[start..=stop];
    let mut plans = vec![];
    if shots.len() < 2 || beat.preferences.rhythm == Some(Rhythm::Fragment) {
        return plans;
    }
    if shots.len() > 5 {
        notes.push("Recut search covers at most five adjacent views. Mark a shorter beat.".to_owned());
        return plans;
    }
    for shot in shots {
        if let Some(why) = recut_constraint(scene, shot) {
            notes.push(format!("Keep {} in place. Its timing or view carries {why}.", shot.id));
            return plans;
        }
    }
    // An expanded reaction may retain one promised shot ID. It must still show that face during
    // the old interval as well as meeting the whole-scene check on the new shot.
    let required = |s: &Shot| scene.expect.iter().any(|e| e.shot() == Some(&s.id));
    if shots.iter().filter(|s| required(s)).count() > 1 {
        notes.push("Keep both shots with face expectations. A merged view would lose a shot ID.".to_owned());
        return plans;
    }
    let first = shots[0].from;
    let end = shots[shots.len() - 1].from + shots[shots.len() - 1].seconds;
    let mut offer = |route: Vec<Shot>, family, gain, cost| {
        let mut trial = scene.clone();
        trial.shots.splice(start..=stop, route);
        plans.push(Plan::new(trial, family, gain, cost));
    };
    // Each bit says to keep that join. No intermediate performs a cut within a requested hold.
    let all = (1_usize << (shots.len() - 1)) - 1;
    for mask in 0..all {
        if mask != 0 && beat.preferences.rhythm == Some(Rhythm::Hold) {
            break;
        }
        let mut route = vec![];
        let mut from = 0;
        for to in 0..shots.len() {
            if to + 1 != shots.len() && mask & (1_usize << to) == 0 {
                continue;
            }
            let choices = &shots[from..=to];
            let preferred = choices
                .iter()
                .find(|s| required(s))
                .or_else(|| choices.iter().find(|s| Some(&s.of) == beat.subject.as_ref()))
                .unwrap_or(&choices[0]);
            let mut view = preferred.clone();
            if to > from {
                view.from = shots[from].from;
                view.seconds = shots[to].from + shots[to].seconds - view.from;
                locked(&mut view);
            }
            route.push(view);
            from = to + 1;
        }
        offer(route, "hold", "Remove interruptions during this beat.", "Some changes of viewpoint disappear.");
    }
    if shots.len() == 2 && !shots.iter().any(required) {
        for edge in [beat.from, beat.until] {
            if first >= edge || edge >= end {
                continue;
            }
            let mut route = shots.to_vec();
            route[0].seconds = edge - first;
            route[1].from = edge;
            route[1].seconds = end - edge;
            offer(route, "boundary", "Put the cut at the edge of the beat.", "The neighbouring view changes length.");
        }
    }
    plans
}

pub(super) fn generate(scene: &Scene, b: &Beat, deep: bool, notes: &mut Vec<String>) -> Vec<Plan> {
    let visits = occurrences(scene);
    let Some(first) = visits.iter().position(|v| v.from < b.until && v.until > b.from) else {
        return vec![];
    };
    let last = visits.iter().rposition(|v| v.from < b.until && v.until > b.from).unwrap_or(first);
    let mut plans = vec![];
    let mut ids = BTreeSet::new();
    if visits.iter().any(|v| v.repeat) || scene.shots.iter().any(|s| !ids.insert(&s.id)) {
        notes.push(
            "Coverage repeats performance time or shot IDs. Keep the original and compare one continuous edit."
                .to_owned(),
        );
        return plans;
    }
    if deep {
        if visits.windows(2).all(|v| (v[1].from - v[0].until).abs() < 0.0001) {
            plans = routes(scene, first, last, b, notes);
            if let Some(held) = plans.first().filter(|plan| plan.family == "hold") {
                let mut variants = variations(&held.scene, first, b, true);
                plans.append(&mut variants);
            }
        } else {
            notes.push("A gap in performance time prevents a safe recut.".to_owned());
        }
    }
    if first != last && b.preferences.rhythm == Some(Rhythm::Hold) {
        // A camera change within a shot cannot repair a cut across a hold.
        return unique(plans, deep);
    }
    for i in first..=last {
        let shot = &scene.shots[i];
        if !shot.automatic() || shot.image.is_some() || !shot.allow.is_empty() {
            notes.push(format!("Keep {} as authored. Check its rig, path, plate or exception by hand.", shot.id));
            continue;
        }
        plans.extend(variations(scene, i, b, deep));
        if !deep || plans.len() >= 32 {
            break;
        }
    }
    unique(plans, deep)
}

fn unique(plans: Vec<Plan>, deep: bool) -> Vec<Plan> {
    let mut distinct: Vec<Plan> = vec![];
    for plan in plans {
        if distinct.iter().all(|other| other.scene.shots != plan.scene.shots) {
            distinct.push(plan);
        }
        if distinct.len() >= if deep { 32 } else { 2 } {
            break;
        }
    }
    distinct
}
