//! Frame evidence for a named action. The brief decides whether these marks matter.
#[cfg(test)]
mod tests;

use block_in_facts::{ActionMark, ActionTrack, Occurrence, Projection, occurrences};
use block_in_motion::Stage;
use block_in_schema::{Attention, Beat, Hand, Rhythm};
use serde::Serialize;

use crate::{Intent, observations::round};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    pub who: String,
    pub with: String,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand: Option<Hand>,
    pub samples: u32,
    pub in_view: u32,
    pub first_time: f32,
    pub first_frame: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_miss: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_gap_metres: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_gap_at: Option<f32>,
}

impl Contact {
    fn start(mark: &ActionMark, frame: usize) -> Self {
        Self {
            who: mark.who.clone(),
            with: mark.with.clone(),
            kind: mark.kind,
            hand: mark.hand,
            samples: 0,
            in_view: 0,
            first_time: mark.time,
            first_frame: frame,
            first_miss: None,
            maximum_gap_metres: None,
            maximum_gap_at: None,
        }
    }

    fn same(&self, who: &str, with: &str, kind: &str, hand: Option<Hand>, time: f32) -> bool {
        self.who == who
            && self.with == with
            && self.kind == kind
            && self.hand == hand
            && (!matches!(self.kind, "hit" | "break" | "tear") || self.first_time.to_bits() == time.to_bits())
    }

    pub(super) const fn missed(&self) -> bool {
        self.in_view * 2 < self.samples
    }

    // Compare each participant and hand separately. A better average cannot buy a lost grip.
    pub(super) fn kept(&self, after: &[Self]) -> bool {
        after.iter().any(|new| {
            new.same(&self.who, &self.with, self.kind, self.hand, self.first_time)
                && u64::from(new.in_view) * u64::from(self.samples) >= u64::from(self.in_view) * u64::from(new.samples)
        })
    }
}

pub(super) fn track(stage: &Stage<'_>, visits: &[Occurrence], b: &Beat) -> Option<ActionTrack> {
    if b.preferences.attention != Some(Attention::Action) || b.preferences.rhythm == Some(Rhythm::Fragment) {
        return None;
    }
    Some(ActionTrack::new(stage, visits, b.subject.as_deref()?, [b.from, b.until]))
}

/// Use the same inherited preferences and event schedule in the full-resolution preview.
pub fn action_tracks(stage: &Stage<'_>) -> Vec<ActionTrack> {
    let Some(language) = &stage.scene().film_language else { return vec![] };
    let visits = occurrences(stage.scene());
    language.beats.iter().filter_map(|b| track(stage, &visits, &Intent::resolve(language, b).beat)).collect()
}

pub(super) fn measure(sample: &Projection, contacts: &mut Vec<Contact>) {
    let frame = sample.film_frame;
    for (mark, visible) in &sample.marks {
        let found = contacts.iter_mut().find(|c| c.same(&mark.who, &mark.with, mark.kind, mark.hand, mark.time));
        let contact = match found {
            Some(c) => c,
            None => contacts.push_mut(Contact::start(mark, frame)),
        };
        contact.samples += 1;
        if *visible {
            contact.in_view += 1;
        } else {
            contact.first_miss.get_or_insert(mark.time);
        }
        if let Some(gap) = mark.gap
            && contact.maximum_gap_metres.is_none_or(|old| round(gap) > old)
        {
            contact.maximum_gap_metres = Some(round(gap));
            contact.maximum_gap_at = Some(mark.time);
        }
    }
}
