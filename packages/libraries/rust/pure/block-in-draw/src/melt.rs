//! What goes soft in the guide film: somebody who rolls, slides or dives, groups of people and props, and all of it.
//!
//! A person turns into a block of room and back. A video model copies the pose of a solid that lies down. A block has no pose, and an edge that fades says that the
//! body does not have to fill it.

use block_in_camera::View;
use block_in_motion::{Figure, Loose, Moment, Solid, lerp};
use glam::{Vec2, Vec3, Vec4};

use crate::mesh::{Corner, Owner};
use crate::num::{real, whole};
use crate::soft::spread_mask;

/// How square the block is: 2 is an egg, and a high number a box with sharp edges.
const SQUARE: f32 = 6.0;
/// Metres that the edge of a stunt fades on each side, and that of a group at its softest.
const EDGE: f32 = 0.09;
const WIDE: f32 = 0.16;
/// How far the whole picture is out of focus at its softest, as a share of its width.
const ALL: f32 = 0.012;
/// Pixels. More than this is a cloud, and slow to draw.
const MOST: f32 = 90.0;

/// Pushes the surface of a solid out to the block, each point along its own way from the middle of the body.
pub(crate) fn melt(corners: &mut [Corner], loose: &Loose) {
    let half = loose.size / 2.0;
    let middle = corners.iter().map(|corner| corner.place).sum::<Vec3>() / real(corners.len().max(1));
    for corner in corners {
        // Above the neck nothing melts.
        let kept = loose.head.map_or(0.0, |(neck, up)| ((corner.place - neck).dot(up) / 0.05).clamp(0.0, 1.0));
        let share = loose.share * (1.0 - kept);
        let way = loose.turn.inverse() * (corner.place - middle).normalize_or(Vec3::Z);
        let power = |value: f32, to: f32| libm::powf(value.abs(), to);
        let sides = way / half;
        let sum = power(sides.x, SQUARE) + power(sides.y, SQUARE) + power(sides.z, SQUARE);
        let mut on = way / libm::powf(sum.max(1e-9), 1.0 / SQUARE);
        let ahead = (on.y / loose.size.y + 0.5).clamp(0.0, 1.0);
        on.z = (on.z + half.z) * lerp(1.0, loose.front, ahead) - half.z;
        let slope = |axis: usize| power(sides[axis], SQUARE - 1.0).copysign(sides[axis]) / half[axis];
        let normal = loose.turn * Vec3::new(slope(0), slope(1), slope(2)).normalize_or(way);
        corner.place = corner.place.lerp(loose.centre + loose.turn * on, share);
        corner.normal = corner.normal.lerp(normal, share).normalize_or(normal);
    }
}

/// One pixel of a clay frame.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dot {
    pub rgb: Vec3,
    /// Metres from the camera. The sky is at infinity.
    pub far: f32,
    pub owner: Option<Owner>,
}

/// Things that go soft as one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Group {
    pub of: Vec<Owner>,
    /// Metres that the edge fades on each side.
    edge: f32,
    /// The middle of each head that keeps its form.
    heads: Vec<Vec3>,
    /// Whether it is one of many things that fall at once.
    pub falls: bool,
}

/// Metres from the middle of a head that still belong to it, and those over which its edge fades. A crisp ball on a cloud
/// is one more form to copy, and without any form nobody sees which way they look.
const HEAD: f32 = 0.135;
const BROW: f32 = 0.05;

/// The middle of a head that keeps its form above a soft body.
fn head(person: &Figure) -> Option<Vec3> {
    let marks = &person.marks;
    person.loose.and_then(|loose| loose.head).map(|_| marks.chin.midpoint(marks.crown))
}

/// Every group that is soft now: those of the scene, and everybody who rolls, slides or dives alone.
pub(crate) fn groups(moment: &Moment) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for haze in moment.hazes.iter().filter(|haze| !haze.of.is_empty()) {
        let people = moment.people.iter().enumerate().filter(|(_, person)| haze.of.contains(&person.id));
        let named = |prop: &Solid| haze.of.iter().any(|name| prop.belongs(name));
        let props = moment.props.iter().enumerate().filter(|(_, prop)| named(prop));
        let of = people.map(|(index, _)| Owner::Person(index)).chain(props.map(|(index, _)| Owner::Prop(index)));
        let of: Vec<Owner> = of.collect();
        let named = moment.people.iter().enumerate().filter(|(index, _)| of.contains(&Owner::Person(*index)));
        let heads = named.filter_map(|(_, person)| head(person)).collect();
        groups.push(Group { of, edge: WIDE * haze.share, heads, falls: haze.falls });
    }
    for (index, person) in moment.people.iter().enumerate() {
        let owner = Owner::Person(index);
        if let Some(loose) = person.loose.filter(|_| !groups.iter().any(|group| group.of.contains(&owner))) {
            groups.push(Group { of: vec![owner], edge: EDGE * loose.share, heads: Vec::new(), falls: false });
        }
    }
    groups.retain(|group| !group.of.is_empty());
    groups
}

/// How far the whole picture is out of focus, in pixels.
pub(crate) fn whole_reach(moment: &Moment, width: usize) -> usize {
    let share = moment.hazes.iter().filter(|haze| haze.of.is_empty()).map(|haze| haze.share).fold(0.0, f32::max);
    whole(share * ALL * real(width))
}

/// Fades the edges of a group into the picture without it.
pub(crate) fn fade(dots: &mut [Dot], behind: &[Dot], group: &Group, view: &View, width: usize) {
    let height = dots.len() / width.max(1);
    let own = |dot: &Dot| dot.owner.is_some_and(|owner| group.of.contains(&owner));
    let (mut near, mut sum, mut count) = (f32::INFINITY, 0.0, 0.0);
    for dot in dots.iter().filter(|dot| own(dot)) {
        (near, sum, count) = (near.min(dot.far), sum + dot.far, count + 1.0);
    }
    if count <= 0.0 {
        return;
    }
    let far = (sum / count).max(0.1);
    let reach = whole((group.edge * view.lens / 36.0 * real(width) / far).min(MOST));
    if reach == 0 {
        return;
    }
    // Only the part of the picture round the group changes. Three times the reach is as far as its colour gets.
    let (mut left, mut right, mut top, mut low) = (width, 0, height, 0);
    for (index, _) in dots.iter().enumerate().filter(|(_, dot)| own(dot)) {
        let (column, row) = (index % width, index / width);
        (left, right, top, low) = (left.min(column), right.max(column), top.min(row), low.max(row));
    }
    let room = 3 * reach + 1;
    let (left, top) = (left.saturating_sub(room), top.saturating_sub(room));
    let (right, low) = ((right + room).min(width - 1), (low + room).min(height - 1));
    let wide = right + 1 - left;
    let places: Vec<usize> =
        (top..=low).flat_map(|row| (left..=right).map(move |column| row * width + column)).collect();
    // The colour of the group goes on past its edge, and gets weaker there.
    let colour = |dot: &Dot| if own(dot) { dot.rgb.extend(1.0) } else { Vec4::ZERO };
    let mask: Vec<Vec4> = places.iter().map(|place| colour(&dots[*place])).collect();
    let soft = spread_mask(&mask, wide, low + 1 - top, reach);
    let heads = skulls(dots, &places, group, view, width);
    let heads = heads.map(|(mask, reach)| spread_mask(&mask, wide, low + 1 - top, reach));
    for (&place, soft) in places.iter().zip(soft) {
        let (dot, back) = (&mut dots[place], &behind[place]);
        let inside = own(dot);
        // What stands in front of the group keeps its own edge.
        if soft.w <= 1e-4 || (!inside && dot.far < near) {
            continue;
        }
        let under = if inside { back.rgb } else { dot.rgb };
        dot.rgb = under.lerp(soft.truncate() / soft.w, soft.w.min(1.0));
    }
    for (place, head) in places.into_iter().zip(heads.into_iter().flatten()).filter(|(_, head)| head.w > 1e-4) {
        let dot = &mut dots[place];
        dot.rgb = dot.rgb.lerp(head.truncate() / head.w, head.w.min(1.0));
    }
}

/// What is seen of the heads that keep their form, over nothing, with a soft edge.
fn skulls(dots: &[Dot], places: &[usize], group: &Group, view: &View, width: usize) -> Option<(Vec<Vec4>, usize)> {
    let size = Vec2::new(real(width), real(dots.len() / width.max(1)));
    // Where each head is in the picture, and how many pixels a metre is there.
    let heads = group.heads.iter().map(|place| view.project(*place)).filter(|at| at.z > 0.1);
    let heads: Vec<(Vec2, f32, f32)> = heads
        .map(|at| ((at.truncate() * Vec2::new(0.5, -0.5) + 0.5) * size, view.lens / 36.0 * size.x / at.z, at.z))
        .collect();
    let metre = heads.iter().map(|(_, metre, _)| *metre).reduce(f32::max)?;
    let seen = places.iter().map(|place| {
        let (dot, here) = (&dots[*place], Vec2::new(real(place % width), real(place / width)));
        let own = dot.owner.is_some_and(|owner| group.of.contains(&owner));
        // The body behind a head is no part of it.
        let head =
            |(at, metre, deep): &(Vec2, f32, f32)| at.distance(here) < HEAD * metre && (dot.far - deep).abs() < HEAD;
        if own && heads.iter().any(head) { dot.rgb.extend(1.0) } else { Vec4::ZERO }
    });
    // Three spreads one after the other, so each goes a third of the way.
    Some((seen.collect(), (whole(BROW * metre) / 3).max(1)))
}

#[cfg(test)]
mod tests {
    use block_in_camera::view;
    use block_in_motion::Stage;
    use block_in_schema::from_json;

    use crate::{Guide, Picture, clay};

    fn slide(time: f32) -> Picture {
        let text = r#"{ "version": 1, "id": "run", "fps": 24, "cast": [ { "id": "red", "height": 1.7, "at": [0, 0], "facing": 0,
            "actions": [ { "kind": "walk", "to": [0, 10], "pace": "run", "start": 0, "end": 3 },
            { "kind": "stunt", "stunt": "slide", "to": [0, 14], "start": 3, "end": 4.2 } ] } ],
            "shots": [ { "id": "runs", "from": 0, "seconds": 8, "of": "red", "size": "full", "lens": 28, "move": ["lead"] } ] }"#;
        let scene = from_json(text.as_bytes()).unwrap();
        let stage = Stage::new(&scene);
        let camera = view(&stage, &scene.shots[0], time, 2.0).unwrap();
        clay(&stage.at(time), &camera, 320, 160, Guide::Plain)
    }

    /// How red each pixel is, from 0 to 255.
    fn red(picture: &Picture) -> Vec<u8> {
        picture.rgb.as_chunks::<3>().0.iter().map(|[red, green, _]| red.saturating_sub(*green)).collect()
    }

    #[test]
    fn a_slide_is_a_low_wide_block_with_soft_edges() {
        let (runs, slides) = (red(&slide(2.0)), red(&slide(3.6)));
        let rows = |red: &[u8]| red.chunks(320).filter(|row| row.iter().any(|value| *value > 90)).count();
        let columns = |red: &[u8]| (0..320).filter(|x| (0..160).any(|y| red[y * 320 + x] > 90)).count();
        assert!(rows(&slides) < columns(&slides) * 3 / 2, "{} {}", rows(&slides), columns(&slides));
        assert!(rows(&runs) > columns(&runs) * 3, "{} {}", rows(&runs), columns(&runs));
        // Between the block and the floor there are many steps, and beside a solid there are few.
        let between = |red: &[u8]| red.iter().filter(|value| (15..80).contains(*value)).count();
        assert!(between(&slides) > between(&runs) * 3, "{} {}", between(&slides), between(&runs));
    }

    /// A cart in front of a wall, with these blurs, at its softest.
    fn cart(blurs: &str) -> Vec<u8> {
        let text = format!(
            r#"{{ "version": 1, "id": "cart", "fps": 24, "props": [ {{ "id": "cart", "at": [0, 0], "size": [1, 1, 1] }},
            {{ "id": "wall", "at": [0, -3], "size": [9, 0.2, 4] }} ], "blurs": [{blurs}],
            "shots": [ {{ "id": "sees", "from": 0, "seconds": 4, "of": "cart", "size": "medium", "lens": 28 }} ] }}"#
        );
        let scene = from_json(text.as_bytes()).unwrap();
        let stage = Stage::new(&scene);
        let camera = view(&stage, &scene.shots[0], 2.0, 2.0).unwrap();
        clay(&stage.at(2.0), &camera, 320, 160, Guide::Plain).rgb
    }

    #[test]
    fn a_soft_prop_leaves_the_rest_sharp_and_a_soft_picture_does_not() {
        let sharp = cart("");
        let changed = |other: &[u8]| sharp.iter().zip(other).filter(|(a, b)| a.abs_diff(**b) > 1).count();
        let prop = changed(&cart(r#"{ "of": ["cart"], "start": 1, "end": 3, "does": "it tips over" }"#));
        let whole = changed(&cart(r#"{ "start": 1, "end": 3, "does": "the room turns" }"#));
        assert!(prop > 100, "{prop}");
        assert!(whole > prop, "{whole} {prop}");
        // Before it begins there is nothing of it.
        assert_eq!(changed(&cart(r#"{ "start": 3, "end": 4, "does": "the room turns" }"#)), 0);
    }
}
