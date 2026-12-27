//! A helper can tow someone lying on the same surface. Follow a closed grip in
//! support space, then let friction finish the short movement left at release.
use block_in_bank::RATE;
use block_in_physics::slide;
use block_in_schema::{Action, Hand, Performer, Pose, Spot};
use glam::Vec2;

use crate::act::{CLIMB, Goal};
use crate::body::trunk;
use crate::track::Walk;
use crate::{ContactGap, Stage, smooth};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Default)]
pub(crate) struct Travel {
    landings: Vec<(f32, Vec2)>,
    pulls: Vec<Pull>,
    bends: Vec<Hold>,
}

#[derive(Debug, Clone, Copy)]
struct Hold {
    start: f32,
    end: f32,
    wrist: Hand,
    ready: f32,
}

impl Hold {
    fn share(self, time: f32) -> f32 {
        smooth(1.0 + (time - self.ready) / 0.55) * (1.0 - smooth((time - self.end) / 0.55))
    }
}

#[derive(Debug, Clone)]
struct Pull {
    hold: Hold,
    path: Walk,
    slack: f32,
    gravity: f32,
}

impl Pull {
    /// Let a bent arm open before both bodies travel together. The speed joins
    /// the walk continuously, even when the grip is released during take-up.
    fn distance(&self, time: f32) -> f32 {
        let moved = (self.path.done(time) - self.path.done(self.hold.start)).max(0.0);
        if moved < 2.0 * self.slack { moved * moved / (4.0 * self.slack) } else { moved - self.slack }
    }

    fn shift(&self, time: f32) -> Vec2 {
        let end = self.hold.end;
        let distance = self.distance(time.min(end));
        let along = (self.path.to - self.path.from).normalize_or_zero();
        if time <= end || end >= self.path.end {
            return along * distance;
        }
        let speed = (distance - self.distance(end - 0.01)) / 0.01;
        along * distance + slide(along * speed, time - end, self.gravity)
    }
}

impl Travel {
    /// The next directed walk starts here and still ends at its authored mark.
    pub(crate) fn offset(&self, time: f32, walks: &[Walk]) -> Vec2 {
        let after = |start: f32| walks.iter().find(|next| next.start > start);
        let weight = |start: f32| {
            if time < start {
                0.0
            } else if let Some(next) = after(start) {
                if time >= next.end { 0.0 } else { 1.0 - next.done(time) / next.length.max(0.001) }
            } else {
                1.0
            }
        };
        let mut at = Vec2::ZERO;
        for &(start, delta) in &self.landings {
            at += delta * (smooth((time - start) / 0.4) * weight(start));
        }
        for pull in &self.pulls {
            if time >= pull.hold.start {
                let until = after(pull.hold.start).map_or(time, |next| next.start.min(time));
                at += pull.shift(until) * weight(pull.hold.start);
            }
        }
        at
    }

    pub(crate) fn bend(&self, time: f32) -> f32 {
        self.bends.iter().map(|hold| hold.share(time) * 0.68).fold(0.0, f32::max)
    }

    pub(crate) fn lift(&self, time: f32) -> [f32; 2] {
        let mut raised = [0.0_f32; 2];
        for pull in &self.pulls {
            let side = usize::from(pull.hold.wrist == Hand::Right);
            raised[side] = raised[side].max(pull.hold.share(time));
        }
        raised
    }
}

fn resting(person: &Performer, time: f32) -> Option<f32> {
    person.actions.iter().find_map(|a| {
        let Action::Pose { pose: Pose::Prone | Pose::Lie, start, end, on: None, .. } = a else { return None };
        (*start..*end).contains(&time).then_some(*end)
    })
}

/// Keep the helper facing the person they are pulling instead of anticipating a turn away.
pub(crate) fn backing(helper: &Performer, cast: &[Performer], time: f32) -> bool {
    helper.actions.iter().any(|a| {
        let Action::Reach { at, spot: Spot::Wrist, start, end, .. } = a else { return false };
        (*start..*end).contains(&time)
            && cast
                .iter()
                .any(|p| p.id == *at && crate::same_floor(p, helper) && p.id != helper.id && resting(p, time).is_some())
    })
}

impl Stage<'_> {
    /// Keep the chest low a little longer while rising with a loaded wrist.
    pub(crate) fn brace(&self, helper: usize, time: f32, prone: &mut f32) {
        if *prone > 0.0
            && *prone < 1.0
            && self.scene.cast[helper]
                .actions
                .iter()
                .any(|a| matches!(a, Action::Pose { pose: Pose::Prone, on: Some(_), end, .. } if time >= *end))
        {
            let share =
                self.contacts[helper].iter().filter(|c| c.wrist.is_some()).map(|c| c.share(time).0).fold(0.0, f32::max);
            *prone += *prone * (1.0 - *prone) * 0.7 * share;
        }
    }

    pub(crate) fn pulls(&mut self) {
        let mut starts = Vec::new();
        for actor in 0..self.scene.cast.len() {
            self.land(actor);
        }
        for (helper, person) in self.scene.cast.iter().enumerate() {
            for action in &person.actions {
                let Action::Walk { start, .. } = action else { continue };
                for contact in &self.contacts[helper] {
                    let Goal::Body(name, Spot::Wrist) = contact.goal else { continue };
                    let Some(wrist) = contact.wrist else { continue };
                    let Some(actor) = self.scene.cast.iter().position(|p| p.id == name) else { continue };
                    let Some(until) = resting(&self.scene.cast[actor], *start) else { continue };
                    if !self.beside(helper, actor) || actor == helper || !(contact.start..contact.end).contains(start) {
                        continue;
                    }
                    let rim = self.tracks[actor].drag.landings.iter().any(|(t, _)| (*t..*t + CLIMB).contains(start));
                    let ready = if rim { *start } else { contact.start };
                    let hold = Hold { start: *start, end: until.min(contact.end), wrist, ready };
                    starts.push((helper, actor, hold));
                }
            }
        }
        starts.sort_by(|a, b| a.2.start.total_cmp(&b.2.start));
        for (helper, actor, hold) in starts {
            self.try_pull(helper, actor, hold);
        }
    }

    /// Without a destination, the climb leaves the hips just inside the rim. The
    /// previous foot mark may be out over the drop. The climb itself blends this in.
    fn land(&mut self, actor: usize) {
        let person = &self.scene.cast[actor];
        for a in &person.actions {
            let Action::Pose { pose: Pose::Hang, end, .. } = a else { continue };
            if resting(person, end + 0.6).is_none() || travelling(person, *end, end + CLIMB) {
                continue;
            }
            let Some(ledge) = self.edge(actor, *end, Pose::Hang) else { continue };
            let target = (ledge.place + ledge.out * (0.42 * trunk(person))).truncate();
            let track = &mut self.tracks[actor];
            let delta = target - track.place(*end);
            track.drag.landings.push((*end, delta));
        }
    }

    fn try_pull(&mut self, helper: usize, actor: usize, hold: Hold) {
        let Some(path) = self.tracks[helper].walk(hold.start) else { return };
        let target = &self.tracks[actor];
        if target.drag.pulls.iter().any(|pull| pull.hold.end.min(pull.path.end) > hold.start)
            || travelling(&self.scene.cast[actor], hold.start, hold.end)
            || (path.from - target.place(hold.start)).dot(path.to - path.from) <= 0.0
        {
            return;
        }
        let slack = 0.2 * trunk(&self.scene.cast[actor]);
        let pull = Pull { hold, path: path.clone(), slack, gravity: self.pull(hold.end).length() };
        let until = hold.end.min(path.end);
        self.tracks[actor].drag.pulls.push(pull);
        self.tracks[helper].drag.bends.push(hold);
        // Test the fitted hands, including the instant before any travel. A miss
        // cannot move someone into reach. If a clasp breaks, coast from that beat.
        let beats = (0..=crate::course::beats(until - hold.start)).map(|i| hold.start + crate::choose::whole(i) / RATE);
        for time in beats.take_while(|t| *t < until) {
            let people = self.people(time);
            let closed = self.contacts_at(&people, time).iter().any(|g| {
                g.who == people[helper].id
                    && g.what == people[actor].id
                    && g.wrist == Some(hold.wrist)
                    && g.gap <= ContactGap::LIMIT
            });
            if !closed {
                self.tracks[helper].drag.bends.pop();
                if let Some(mut pull) = self.tracks[actor].drag.pulls.pop()
                    && time > hold.start
                {
                    pull.hold.end = time;
                    pull.gravity = self.pull(time).length();
                    self.tracks[helper].drag.bends.push(pull.hold);
                    self.tracks[actor].drag.pulls.push(pull);
                }
                break;
            }
        }
    }
}

fn travelling(person: &Performer, from: f32, until: f32) -> bool {
    person.actions.iter().any(|a| {
        matches!(a, Action::Walk { start, end, .. } | Action::Stunt { start, end, .. }
            if *end > from && *start < until)
    })
}
