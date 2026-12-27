//! A clock driven by travel in the frame of the animal's support.
//! Sampling it backwards gives the location of each footprint across the whole take.

use block_in_schema::Prop;
use glam::Vec2;

use crate::choose::whole;
use crate::{forward, glide, lerp, right_of, smooth};

#[derive(Debug, Clone, Copy)]
struct Mark {
    time: f32,
    at: Vec2,
    facing: f32,
    cycle: f32,
    distance: f32,
    run: f32,
}

impl Mark {
    fn between(self, other: Self, share: f32) -> Self {
        Self {
            time: lerp(self.time, other.time, share),
            at: self.at.lerp(other.at, share),
            facing: lerp(self.facing, other.facing, share),
            cycle: lerp(self.cycle, other.cycle, share),
            distance: lerp(self.distance, other.distance, share),
            run: lerp(self.run, other.run, share),
        }
    }

    fn footprint(self, mount: Vec2) -> Vec2 {
        self.at + (right_of(self.facing) * mount.x + forward(self.facing) * mount.y).truncate() * 0.93
    }
}

#[derive(Debug, Clone)]
pub(super) struct Trail {
    marks: Vec<Mark>,
    rests: Vec<Mark>,
    offset: [f32; 4],
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Target {
    pub step: i32,
    pub planted: bool,
    pub at: Vec2,
    pub height: f32,
}

impl Trail {
    pub(super) fn new(trunk: &Prop, tall: f32) -> Self {
        let mark = |time| {
            let at = glide(trunk.moves.iter().filter_map(|key| Some((key.time, key.at?))), time);
            let turn = glide(trunk.moves.iter().filter_map(|key| Some((key.time, [key.facing?]))), time);
            Mark {
                time,
                at: at.unwrap_or(trunk.at).into(),
                facing: turn.map_or(trunk.facing, |[bearing]| bearing),
                cycle: 0.0,
                distance: 0.0,
                run: 0.0,
            }
        };
        let first = mark(trunk.moves.first().map_or(0.0, |key| key.time));
        let mut marks = vec![first];
        let mut previous = first;
        let mut fastest = 0.0_f32;
        for key in trunk.moves.iter().skip(1) {
            let start = previous.time;
            let samples = crate::course::beats(2.0 * (key.time - start)).clamp(4, 256);
            for index in 1..=samples {
                let share = whole(index) / whole(samples);
                let mut now = mark(lerp(start, key.time, share));
                // Turning in place also takes steps. Include the arc of the farthest hip.
                let turn = (now.facing - previous.facing).abs().to_radians();
                let travel = (previous.at.distance(now.at) + 0.36 * trunk.size[1] * turn) / tall;
                let speed = travel / (now.time - previous.time).max(1e-5);
                now.run = smooth((speed - 0.8) / 4.5);
                now.distance = previous.distance + travel;
                now.cycle = previous.cycle + travel / lerp(0.87, 2.18, now.run);
                fastest = fastest.max(speed);
                marks.push(now);
                previous = now;
            }
        }
        // The leading foreleg and its partner come down in succession at a gallop.
        // Keep one lead through a change of pace so a leg cannot skip half a step.
        let offset = if fastest > 2.8 { [0.57, 0.12, 0.45, 0.0] } else { [0.0, 0.5, 0.5, 0.0] };
        let mut rests = Vec::<Mark>::new();
        for pair in marks.windows(2) {
            if pair[0].distance > 0.0
                && pair[1].distance < previous.distance
                && pair[1].distance <= pair[0].distance
                && rests.last().is_none_or(|stop| stop.distance < pair[1].distance)
            {
                rests.push(pair[1]);
            }
        }
        Self { marks, rests, offset }
    }

    fn sample(&self, value: f32, along: fn(&Mark) -> f32) -> Mark {
        let next = self.marks.partition_point(|mark| along(mark) < value);
        let before = self.marks[next.saturating_sub(1)];
        let Some(after) = self.marks.get(next) else { return before };
        let span = along(after) - along(&before);
        if span < 1e-6 {
            return before;
        }
        before.between(*after, (value - along(&before)) / span)
    }

    #[expect(clippy::cast_possible_truncation, reason = "An integer step number during a single film.")]
    pub(super) fn target(&self, leg: usize, mount: Vec2, time: f32) -> Target {
        let now = self.sample(time, |mark| mark.time);
        let count = now.cycle + self.offset[leg];
        let from = count.floor() - self.offset[leg];
        // A pause in the middle of the path ends one stride and starts another.
        // Otherwise the paw in swing would stay up through the entire pause.
        let next = self.rests.partition_point(|stop| stop.cycle < now.cycle);
        let start = next
            .checked_sub(1)
            .map(|index| self.rests[index])
            .filter(|stop| stop.cycle > from)
            .unwrap_or_else(|| self.sample(from, |mark| mark.cycle));
        let end = self
            .rests
            .get(next)
            .copied()
            .filter(|stop| stop.cycle < from + 1.0)
            .unwrap_or_else(|| self.sample(from + 1.0, |mark| mark.cycle));
        let half = |mark: Mark| lerp(0.285, 0.113, mark.run);
        // A change of speed alters the length of a stride. Bound the stance by
        // reach on both sides, including on the first fast step from rest.
        let leaves = (start.cycle + half(start)).min(self.sample(start.distance + 0.24, |m| m.distance).cycle);
        let lands = (end.cycle - half(end)).max(self.sample(end.distance - 0.24, |m| m.distance).cycle);
        let a = start.footprint(mount);
        let b = end.footprint(mount);
        // At a rest the first and last strides may be short. A clipped pair of
        // footprints should give a smaller swing, never an instantaneous switch.
        let travel = end.cycle - start.cycle;
        let (leaves, lands) = if lands - leaves < travel * 0.3 {
            (start.cycle + 0.33 * travel, end.cycle - 0.33 * travel)
        } else {
            (leaves, lands)
        };
        let step = (count.floor() + whole(next) + f32::from(now.cycle > leaves)) as i32;
        if now.cycle <= leaves || now.cycle >= lands {
            let at = if now.cycle <= leaves { a } else { b };
            return Target { step, planted: true, at, height: 0.0 };
        }
        let swing = smooth((now.cycle - leaves) / (lands - leaves));
        let arc = 4.0 * swing * (1.0 - swing);
        let height = lerp(0.105, 0.205, now.run) * arc * travel.min(1.0);
        Target { step, planted: false, at: a.lerp(b, swing), height }
    }
}
