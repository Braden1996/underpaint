//! How a film flows from frame to frame: where it cuts, where it leaps, and where a frame stands twice.
//!
//! Everything is told from one number for each frame: how much it differs from the one before, from 0 to 1.

/// Less change than this is nothing that a viewer sees.
const SEEN: f32 = 0.035;
/// Frames on either side that say what is usual.
const ROUND: usize = 6;
/// Frames on either side that a fast move would change as well.
const CLOSE: usize = 3;
/// A leap changes the picture this many times as much as the calmer side of it, and as any frame close to it. These found the
/// four leaps that somebody had seen in a finished run of 17 s, and nothing in another run without any.
const LEAP: f32 = 2.0;
const ALONE: f32 = 1.25;
/// The picture has to move this much for a frame that stands still to be a fault, and that frame no more than this share.
const MOVES: f32 = 0.02;
const STILL: f32 = 0.15;

/// The frames at which something happens to the flow, by number.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Flow {
    /// The picture is another one at once.
    pub cuts: Vec<usize>,
    /// It goes on, and yet it leaps: the camera, somebody, or what they wear.
    pub leaps: Vec<usize>,
    /// The frame before stands there again while everything moves.
    pub repeats: Vec<usize>,
}

/// Reads the flow of a film.
pub fn flow(changes: &[f32]) -> Flow {
    let mut flow = Flow::default();
    for (index, change) in changes.iter().enumerate() {
        if cut(changes, index) {
            flow.cuts.push(index);
            continue;
        }
        // The first frame has none before it.
        let before = &changes[index.saturating_sub(ROUND).max(1).min(index)..index];
        let after = &changes[index + 1..(index + 1 + ROUND).min(changes.len())];
        if before.len() < CLOSE || after.len() < CLOSE {
            continue;
        }
        let calm = usual(before).min(usual(after));
        let next = before.iter().rev().take(CLOSE).chain(after.iter().take(CLOSE)).copied().fold(0.0, f32::max);
        if *change > SEEN && *change > LEAP * calm && *change > ALONE * next {
            flow.leaps.push(index);
        } else if calm > MOVES && *change < STILL * calm {
            flow.repeats.push(index);
        }
    }
    flow
}

/// Whether the picture changes at once here. A fast move changes many frames in a row, and a cut changes one.
fn cut(changes: &[f32], index: usize) -> bool {
    let near = |reach: usize| &changes[index.saturating_sub(reach)..(index + reach + 1).min(changes.len())];
    let mut close = near(CLOSE).to_vec();
    close.sort_by(f32::total_cmp);
    // The most that any other frame near it changes, if this one changes the most.
    let next = close.iter().rev().nth(1).copied().unwrap_or(0.0);
    let change = changes[index];
    change > SEEN && change > 4.0 * usual(near(ROUND)) && change > 1.6 * next
}

fn usual(changes: &[f32]) -> f32 {
    let mut sorted = changes.to_vec();
    sorted.sort_by(f32::total_cmp);
    sorted.get(sorted.len() / 2).copied().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::flow;

    #[test]
    fn a_cut_is_one_change_and_a_fast_move_is_many() {
        let mut changes = vec![0.01; 60];
        changes[20] = 0.2;
        for change in &mut changes[40..46] {
            *change = 0.12;
        }
        let flow = flow(&changes);
        assert_eq!(flow.cuts, [20]);
        assert!(flow.leaps.is_empty() && flow.repeats.is_empty(), "{flow:?}");
    }

    /// Measured in two finished takes of one long shot, in thousandths.
    fn taken(changes: &[u16]) -> super::Flow {
        flow(&changes.iter().map(|change| f32::from(*change) / 1000.0).collect::<Vec<_>>())
    }

    #[test]
    fn a_gown_that_is_there_at_once_is_a_leap() {
        let gown = [32, 34, 35, 35, 37, 37, 38, 42, 42, 100, 22, 23, 22, 23, 22, 25, 24];
        assert_eq!(taken(&gown).leaps, [9]);
        let beam = [23, 22, 27, 22, 21, 21, 24, 20, 18, 23, 20, 19, 22, 20, 71, 45, 54, 51, 42, 44, 42];
        assert_eq!(taken(&beam).leaps, [14]);
        let quick = [40, 40, 48, 50, 60, 73, 94, 95, 95, 96, 111, 114, 119, 115, 108, 113, 123, 116, 109, 103, 95, 86];
        assert_eq!(taken(&quick), super::Flow::default());
    }

    #[test]
    fn a_frame_that_stands_twice_is_found() {
        let twice = [57, 53, 51, 48, 44, 2, 52, 34, 1, 49, 36, 1, 35, 50, 41, 40, 39];
        assert_eq!(taken(&twice).repeats, [5, 8, 11]);
        assert_eq!(taken(&[4, 3, 2, 3, 0, 2, 3, 4, 2, 3]).repeats, Vec::<usize>::new());
    }
}
