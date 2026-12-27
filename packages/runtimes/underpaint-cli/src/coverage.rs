//! Frame evidence, measured before softening. Keep editorial policies separate from the raster.
use std::collections::{BTreeMap, BTreeSet};

use block_in_camera::View;
use block_in_draw::{Guide, Measurement, measure_with_masks};
use block_in_motion::{Moment, Stage};
use block_in_schema::{Action, Direction, Expect, Scene, Shot, Size};
use serde::Serialize;

use crate::{Fault, film};

#[derive(Clone, Copy)]
pub(crate) struct Grid<'a> {
    pub width: usize,
    pub height: usize,
    pub guide: Guide,
    pub watch: &'a [String],
}

impl<'a> Grid<'a> {
    pub(crate) fn new(scene: &Scene, guide: Guide, width: u16, watch: &'a [String]) -> Result<Self, Fault> {
        let [w, h] = scene.picture.map(usize::from);
        let width = usize::from(width);
        if width < 16 || width > w || h == 0 {
            return Err(format!("choose a width from 16 to {w} and a positive scene height").into());
        }
        let height = (h * width).div_ceil(w);
        if width * height > 4096 * 4096 {
            return Err("use --width for a raster of at most 16 megapixels".into());
        }
        Ok(Self { width, height, guide, watch })
    }

    pub(crate) fn sample(self, stage: &Stage<'_>, shot: &Shot, time: f32) -> Result<Sample, Fault> {
        let moment = stage.filmed(shot, time);
        let view = film::camera(stage, shot, time)?;
        let names = moment.people.iter().map(|p| &p.id).chain(moment.props.iter().map(|p| &p.id));
        let mut wanted = Vec::new();
        for (name, id) in names.zip(2_u32..) {
            let mut need = demand(stage.scene(), shot, name, time);
            if need == Need::Other && stage.beasts().any(|root| root == name) {
                need = Need::Pursuer;
            }
            let need = if self.watch.contains(name)
                && matches!(need, Need::Other | Need::Guard | Need::Listener | Need::Pursuer)
            {
                Need::Show
            } else {
                need
            };
            if need != Need::Other {
                wanted.push((name.clone(), id, need));
            }
        }
        let ids = wanted.iter().map(|(_, id, _)| *id).collect::<Vec<_>>();
        let (raster, masks) = measure_with_masks(&moment, &view, self.width, self.height, self.guide, &ids);
        let subjects = wanted
            .into_iter()
            .zip(masks)
            .map(|((name, id, need), mask)| {
                let mut subject = Subject::count(self, &raster, &mask, name, id, need);
                if self.guide != Guide::Empty {
                    subject.assess(shot, &moment, &view, self, &raster);
                }
                subject
            })
            .collect();
        Ok(Sample { moment, view, raster, subjects })
    }
}

pub(crate) struct Sample {
    pub moment: Moment,
    pub view: View,
    pub raster: Measurement,
    pub subjects: Vec<Subject>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Need {
    Other,
    Guard,
    Pursuer,
    Listener,
    Show,
    Face,
    Hide,
}

fn demand(scene: &Scene, shot: &Shot, name: &str, time: f32) -> Need {
    let partner = shot.rig.as_ref().is_some_and(|rig| rig.partners().iter().any(|id| id == name));
    let mut need = if name == shot.of || partner { Need::Show } else { Need::Other };
    let person = scene.cast.iter().find(|p| p.id == name);
    if need == Need::Other && (person.is_some() || shot.over.as_deref() == Some(name)) {
        need = Need::Guard;
    }
    if need == Need::Guard
        && (shot.over.as_deref() == Some(name)
            || scene.cast.iter().any(|actor| {
                actor.id == shot.of
                    && actor.actions.iter().any(|a| {
                        matches!(a,Action::Say{to:Some(listener),start,end,..}
            if listener==name && *start<shot.from+shot.seconds && *end>shot.from)
                    })
            }))
    {
        need = Need::Listener;
    }
    for cue in &scene.direction {
        match cue {
            Direction::OnCamera { who }
                if who == name
                    && person.is_some_and(|p| {
                        p.actions.iter().any(|a| matches!(a,Action::Say{start,end,..} if *start<=time && time<*end))
                    }) =>
            {
                need = Need::Face;
            }
            Direction::Carry { who, what, start, end, .. }
                if *who == shot.of && what == name && *start <= time && time < *end =>
            {
                need = Need::Show;
            }
            Direction::Fixed { what, .. } if what == name && need == Need::Other => need = Need::Guard,
            Direction::Fixed { .. }
            | Direction::RunThrough { .. }
            | Direction::Assist { .. }
            | Direction::Support { .. }
            | Direction::Carry { .. }
            | Direction::OnCamera { .. }
            | Direction::Cast { .. } => {}
        }
    }
    for rule in scene.expect.iter().filter(|one| one.shot() == Some(&shot.id)) {
        match rule {
            Expect::Hides { what, .. } if what == name => return Need::Hide,
            Expect::ShowsFace { who, .. } if who == name => need = Need::Face,
            Expect::Sees { what, .. } | Expect::Reads { what, .. } | Expect::Fills { what, .. }
                if what == name && need != Need::Face =>
            {
                need = Need::Show;
            }
            Expect::Sees { .. }
            | Expect::Hides { .. }
            | Expect::ShowsFace { .. }
            | Expect::Reads { .. }
            | Expect::LeftOf { .. }
            | Expect::Fills { .. }
            | Expect::Goes { .. }
            | Expect::CameraHeight { .. }
            | Expect::Near { .. }
            | Expect::Faces { .. }
            | Expect::Holds { .. }
            | Expect::Misses { .. } => {}
        }
    }
    need
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Risk {
    Missing,
    Obscured,
    Revealed,
    OutOfFrame,
    Cropped,
    TooSmall,
    FaceOutside,
    FaceBlocked,
    FacingAway,
}

impl Risk {
    pub(crate) const fn fix(self) -> &'static str {
        match self {
            Self::Missing | Self::OutOfFrame => "Check the guide shape and pan to include the subject.",
            Self::Obscured => "Move the camera around the foreground blocker.",
            Self::Revealed => "Preserve the intended concealment until the reveal.",
            Self::Cropped => "Widen the frame or move the aim away from the edge.",
            Self::TooSmall => "Tighten the lens or bring the camera closer.",
            Self::FaceOutside => "Leave room for the eyes and chin while the actor speaks.",
            Self::FaceBlocked => "Move around the obstruction over the speaker’s eyes and mouth.",
            Self::FacingAway => "Move toward the front of the face or stage an offscreen line.",
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct Subject {
    pub name: String,
    pub owner: u32,
    pub face_cosine: Option<f32>,
    need: Need,
    pub visible_pixels: u32,
    pub silhouette_pixels: u32,
    pub visible_fraction: Option<f64>,
    pub frame_share: f64,
    pub blocked_by: BTreeMap<u32, u32>,
    pub touches_border: bool,
    #[serde(skip)]
    whole_height: Option<f32>,
    pub risks: BTreeSet<Risk>,
}

impl Subject {
    fn count(grid: Grid<'_>, raster: &Measurement, mask: &[bool], name: String, owner: u32, need: Need) -> Self {
        let mut blocked_by = BTreeMap::new();
        let (mut visible_pixels, mut silhouette_pixels) = (0_u32, 0_u32);
        let mut touches_border = false;
        for (at, (&inside, &winner)) in mask.iter().zip(&raster.ids).enumerate() {
            if !inside {
                continue;
            }
            silhouette_pixels += 1;
            if winner == owner {
                visible_pixels += 1;
            } else {
                *blocked_by.entry(winner).or_default() += 1;
            }
            touches_border |= at < grid.width
                || at >= mask.len() - grid.width
                || at % grid.width == 0
                || at % grid.width == grid.width - 1;
        }
        let visible_fraction =
            (silhouette_pixels > 0).then(|| f64::from(visible_pixels) / f64::from(silhouette_pixels));
        let frame_share = f64::from(visible_pixels) / f64::from(u32::try_from(mask.len()).unwrap_or(u32::MAX));
        Self {
            name,
            owner,
            face_cosine: None,
            need,
            visible_pixels,
            silhouette_pixels,
            visible_fraction,
            frame_share,
            blocked_by,
            touches_border,
            whole_height: None,
            risks: BTreeSet::new(),
        }
    }

    fn height(&self, moment: &Moment, view: &View) -> Option<f32> {
        let body = moment.people.iter().find(|p| p.id == self.name)?;
        let depth = view.project(body.marks.waist).z;
        (depth > 0.05).then(|| body.height * view.lens * view.aspect / (36.0 * depth))
    }

    fn assess(&mut self, shot: &Shot, moment: &Moment, view: &View, grid: Grid<'_>, raster: &Measurement) {
        if shot.size == Size::Full {
            self.whole_height = self.height(moment, view);
        }
        if self.need == Need::Hide && self.visible_pixels > 0 {
            self.risks.insert(Risk::Revealed);
        }
        if !matches!(self.need, Need::Show | Need::Face) {
            return;
        }
        if self.silhouette_pixels == 0 {
            self.risks.insert(Risk::OutOfFrame);
        } else if self.visible_pixels == 0 {
            self.risks.insert(Risk::Missing);
        } else if self.visible_fraction.is_some_and(|v| v < 0.25) {
            self.risks.insert(Risk::Obscured);
        }
        let whole = matches!(shot.size, Size::Full | Size::Wide | Size::Establishing);
        let partner = shot.rig.as_ref().is_some_and(|rig| rig.partners().contains(&self.name));
        if (self.name == shot.of || partner) && self.touches_border && whole {
            self.risks.insert(Risk::Cropped);
        }
        if self.name != shot.of && self.need != Need::Face {
            return;
        }
        let Some(body) = moment.people.iter().find(|p| p.id == self.name) else {
            return;
        };
        let eyes = view.project(body.marks.eyes);
        let chin = view.project(body.marks.chin);
        if self.need == Need::Face {
            if [eyes, chin].iter().any(|p| p.z <= 0.05 || p.x.abs() > 0.95 || p.y.abs() > 0.95) {
                self.risks.insert(Risk::FaceOutside);
            }
            if crate::landmarks::blocked(view, grid.width, grid.height, raster, body, self.owner) {
                self.risks.insert(Risk::FaceBlocked);
            }
            let facing = body.face.dot((view.eye - body.marks.eyes).normalize_or_zero());
            self.face_cosine = Some(facing);
            if facing < 0.0 {
                self.risks.insert(Risk::FacingAway);
            }
            let head = body.marks.crown.distance(body.marks.chin) * view.lens * view.aspect / 36.0;
            if eyes.z > 0.05 && head / eyes.z < 0.08 {
                self.risks.insert(Risk::TooSmall);
            }
        }
    }

    /// Keep readable secondary players and props. A silhouette with no samples is unknown.
    pub(crate) fn preserves(&self, old: &Self) -> bool {
        self.keeps(old, old.frame_share * 0.45)
    }

    /// A readable full body can replace an enlarged blob. Require both scale and visible area.
    pub(crate) fn keeps_readable(&self, old: &Self) -> bool {
        self.keeps_at_height(old, self.whole_height)
    }

    /// A wide view may be the only way to keep the pair on the original side of the line.
    pub(crate) fn keeps_in_pair(&self, old: &Self, view: &Sample) -> bool {
        self.keeps_at_height(old, self.height(&view.moment, &view.view))
    }

    fn keeps_at_height(&self, old: &Self, height: Option<f32>) -> bool {
        let minimum = if height.is_some_and(|h| h >= 0.35) && self.need != Need::Face && self.visible_pixels >= 8 {
            (old.frame_share * 0.45).min(0.008)
        } else {
            old.frame_share * 0.45
        };
        self.keeps(old, minimum)
    }

    fn keeps(&self, old: &Self, minimum: f64) -> bool {
        if self.name != old.name || !self.risks.is_subset(&old.risks) {
            return false;
        }
        if self.need == Need::Hide {
            return self.visible_pixels <= old.visible_pixels;
        }
        let readable = old.visible_fraction.is_some_and(|v| v >= 0.25) && old.visible_pixels >= 8;
        if !readable
            || (self.need == Need::Guard && old.frame_share < 0.015)
            || (self.need == Need::Pursuer && old.frame_share < 0.001)
        {
            return true;
        }
        self.visible_fraction.is_some_and(|v| v >= 0.25) && self.frame_share >= minimum
    }
}
