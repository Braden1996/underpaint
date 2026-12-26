//! Where each thing is: in a hand, on what carries it, swung open, or fallen.

use block_in_schema::{Action, Hand, Prop};

use crate::body::Figure;
use crate::falls::whole;
use crate::ride::{Base, formed, stood};
use crate::solid::{Guise, Solid, in_hand};
use crate::stage::Stage;
use crate::time::smooth;

impl Stage<'_> {
    pub(crate) fn solids(&self, time: f32, people: &[Figure]) -> Vec<Solid> {
        let props = self.scene.props.iter();
        props
            .map(|prop| {
                let solid = self.solid(prop, time, people);
                Solid { guise: self.guise(prop, &solid), ..solid }
            })
            .collect()
    }

    /// What the plain guide shows in the place of a prop.
    fn guise(&self, prop: &Prop, solid: &Solid) -> Guise {
        let on = |prop: &Prop| self.scene.props.iter().find(|one| Some(&one.id) == prop.on.as_ref());
        // The lint finds props that carry each other. Here the walk only has to end.
        let mut below = std::iter::successors(on(prop), |one| on(one)).take(self.scene.props.len());
        if below.any(|one| one.guide.is_some()) {
            return Guise::Covered;
        }
        let Some(forms) = &prop.guide else { return Guise::Itself };
        Guise::Forms(forms.iter().map(|form| formed(form, solid)).collect())
    }

    pub(crate) fn solid(&self, prop: &Prop, time: f32, people: &[Figure]) -> Solid {
        let kept = self.keeps.iter().find(|keep| keep.prop == prop.id && (keep.start..keep.end).contains(&time));
        let holder = kept.and_then(|keep| Some((keep, people.get(keep.person)?)));
        if let Some((keep, person)) = holder {
            return in_hand(prop, keep, person, keep.turn(&self.scene.cast, time));
        }
        self.unheld(prop, time, people)
    }

    /// A prop that no hand has: on its carrier, or where it lies.
    pub(crate) fn unheld(&self, prop: &Prop, time: f32, people: &[Figure]) -> Solid {
        if let Some(solid) = self.fallen(prop, time) {
            return solid;
        }
        let Some(name) = &prop.on else { return self.lying(prop, time) };
        if let Some(person) = people.iter().find(|person| person.id == *name) {
            return stood(prop, time, Some((name, Base::body(person, prop.spot.unwrap_or_default()))));
        }
        let carrier = self.scene.props.iter().find(|one| one.id == *name && one.on.as_ref() != Some(&prop.id));
        let carrier = carrier.map(|carrier| self.solid(carrier, time, people));
        let root = carrier.as_ref().map(|carrier| (carrier.root.as_deref().unwrap_or(name), Base::of(carrier)));
        let mut solid = stood(prop, time, root);
        // The parts of something that broke are in its heap.
        let whole = self.falls.as_ref().and_then(|falls| Some(falls.broken(&whole(self.scene, prop)?.id, time)));
        solid.size *= (1.0 - whole.unwrap_or(0.0)).max(0.001);
        solid
    }

    /// Where physics has taken it.
    fn fallen(&self, prop: &Prop, time: f32) -> Option<Solid> {
        self.falls.as_ref()?.solid(self.scene, prop, time)
    }

    /// A prop that nobody holds: where it was put, where it fell, or how far it has swung open.
    pub(crate) fn lying(&self, prop: &Prop, time: f32) -> Solid {
        if let Some(solid) = self.fallen(prop, time) {
            return solid;
        }
        let solid = self.swung(prop, time);
        let last = self.keeps.iter().filter(|keep| keep.prop == prop.id && keep.end <= time);
        let Some(keep) = last.max_by(|a, b| a.end.total_cmp(&b.end)) else { return solid };
        let holder = self.figure(keep.person, keep.end - 0.001, [None; 2]);
        let turn = keep.turn(&self.scene.cast, keep.end);
        let from = in_hand(prop, keep, &holder, turn);
        let since = time - keep.end;
        // It falls on the highest thing below it.
        let below = self.scene.props.iter().filter(|other| other.id != prop.id && other.on.is_none());
        let below = below.map(|other| stood(other, time, None));
        let tops = below.filter(|other| {
            let local = other.local(from.centre).abs();
            local.x < other.size.x / 2.0 && local.y < other.size.y / 2.0 && other.centre.z < from.centre.z
        });
        let floor = tops.map(|other| other.size.z.mul_add(0.5, other.centre.z)).fold(0.0, f32::max);
        let high = 4.9_f32.mul_add(-since * since, from.centre.z).max(floor + prop.size[2] / 2.0);
        Solid { centre: from.centre.with_z(high), ..solid.turned(from.facing + turn) }
    }

    fn swung(&self, prop: &Prop, time: f32) -> Solid {
        let mut solid = stood(prop, time, None);
        for action in self.scene.cast.iter().flat_map(|person| &person.actions) {
            if let Action::Open { prop: name, hinge, degrees, start, end, .. } = action
                && *name == prop.id
                && time > *start
            {
                let turn = degrees * smooth((time - start) / (end - start).max(0.05));
                let edge = if *hinge == Hand::Left { -0.5 } else { 0.5 } * solid.size.x;
                let pivot = solid.centre + solid.axes[0] * edge;
                let facing = solid.facing + turn;
                solid = solid.turned(facing);
                solid.centre = pivot - solid.axes[0] * edge;
            }
        }
        solid
    }
}
