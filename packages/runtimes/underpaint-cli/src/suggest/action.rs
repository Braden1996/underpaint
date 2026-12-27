//! Compare contact landmarks against the actual guide surfaces at both preview resolutions.
use block_in_facts::{ActionMark, ActionTrack};
use block_in_language::action_tracks;
use block_in_motion::Stage;

use crate::{
    Fault,
    coverage::{Grid, Sample},
    landmarks,
};

pub(super) struct Guard<'a> {
    old: &'a Stage<'a>,
    new: &'a Stage<'a>,
    tracks: Vec<(ActionTrack, ActionTrack)>,
}

impl<'a> Guard<'a> {
    pub(super) fn new(old: &'a Stage<'a>, new: &'a Stage<'a>) -> Self {
        let tracks = action_tracks(old).into_iter().zip(action_tracks(new)).collect();
        Self { old, new, tracks }
    }

    pub(super) fn check(
        &self,
        grid: Grid<'_>,
        frame: usize,
        (time, old): (f32, &Sample),
        (at, new): (f32, &Sample),
    ) -> Result<(), Fault> {
        for (before, after) in &self.tracks {
            let prior = before.marks(self.old, &old.moment, frame, time);
            let next = after.marks(self.new, &new.moment, frame, at);
            for mark in &prior {
                if !visible(grid, old, mark) {
                    continue;
                }
                let same = |m: &ActionMark| {
                    m.who == mark.who
                        && m.with == mark.with
                        && m.hand == mark.hand
                        && m.kind == mark.kind
                        && (m.time - mark.time).abs() <= (time - at).abs()
                };
                if !next.iter().any(|m| same(m) && visible(grid, new, m)) {
                    return Err(format!(
                        "{} and {} lose their {} at {:.3} s (frame {frame}, width {}). Keep the contact in frame.",
                        mark.who, mark.with, mark.kind, mark.time, grid.width
                    )
                    .into());
                }
            }
        }
        Ok(())
    }
}

/// Either participant can cover the exact pixel where the two meet. Both should appear in the shot.
fn visible(grid: Grid<'_>, sample: &Sample, mark: &ActionMark) -> bool {
    let owner = |name: &str| {
        let moment = &sample.moment;
        let ids = moment.people.iter().map(|p| &p.id).chain(moment.props.iter().map(|p| &p.id));
        ids.zip(2_u32..).find(|(id, _)| *id == name).map(|(_, owner)| owner)
    };
    let Some(first) = owner(&mark.who) else { return false };
    let second = owner(&mark.with).or_else(|| (mark.with == "ground").then_some(1));
    mark.points().all(|point| {
        landmarks::owner(&sample.view, [grid.width, grid.height], &sample.raster, point.to_array())
            .is_some_and(|pixel| pixel == first || Some(pixel) == second)
    }) && sample.raster.ids.contains(&first)
        && second.is_none_or(|id| sample.raster.ids.contains(&id))
}

#[cfg(test)]
mod tests {
    use block_in_draw::Guide;
    use block_in_motion::Stage;
    use block_in_schema::from_json;

    use super::{Grid, Guard};

    #[test]
    fn native_comparison_checks_a_landing_even_when_the_prop_remains_visible() {
        let scene = from_json(
            br#"{"version":1,"id":"landing","fps":24,"picture":[320,180],
          "props":[{"id":"crate","at":[0,0],"lift":1.5,"size":[1,1,1],"body":{}}],
          "shots":[{"id":"all","from":0,"seconds":2,"of":"crate","size":"wide","lens":28,
             "rig":{"base":{"kind":"fixed","eye":[0,-5,1],"at":[0,0,1]}}}],
          "filmLanguage":{"beats":[{"id":"down","from":0,"until":2,"subject":"crate","attention":"action"}]}}"#,
        )
        .unwrap();
        let mut tighter = scene.clone();
        tighter.shots[0].lens = 85.0;
        let old = Stage::new(&scene);
        let new = old.refilm(&tighter);
        let guard = Guard::new(&old, &new);
        let impact = old.impacts()[0].start;
        let (frame, time) = (0_u16..48)
            .map(|i| (usize::from(i), f32::from(i) / 24.0))
            .min_by(|a, b| (a.1 - impact).abs().total_cmp(&(b.1 - impact).abs()))
            .unwrap();
        for width in [240, 320] {
            let grid = Grid::new(&scene, Guide::Plain, width, &[]).unwrap();
            let wide = grid.sample(&old, &scene.shots[0], time).unwrap();
            let close = grid.sample(&new, &tighter.shots[0], time).unwrap();
            assert!(close.raster.ids.contains(&2));
            guard.check(grid, frame, (time, &wide), (time, &wide)).unwrap();
            let error = guard.check(grid, frame, (time, &wide), (time, &close)).unwrap_err();
            assert!(error.to_string().contains("crate and ground"));
        }
    }
}
