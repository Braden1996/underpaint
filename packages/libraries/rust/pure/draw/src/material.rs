//! What surfaces are made of. Each pattern has its real size, so a wall shows how far away it is.

use glam::{Vec2, Vec3};
use underpaint_schema::{Colour, Material};

/// How a surface takes the light at one place.
#[derive(Clone, Copy)]
pub(crate) struct Paint {
    pub colour: Vec3,
    /// How much it shines, from 0 to 1.
    pub shine: f32,
}

/// The colour as light, which is not how a file stores it.
pub(crate) fn linear(Colour(parts): Colour) -> Vec3 {
    Vec3::from(parts.map(|part| {
        let share = f32::from(part) / 255.0;
        if share <= 0.040_45 { share / 12.92 } else { libm::powf((share + 0.055) / 1.055, 2.4) }
    }))
}

/// The colour that a material has when the scene names no other.
pub(crate) const fn usual(material: Material) -> Colour {
    Colour(match material {
        Material::Plaster => [0xc9, 0xc2, 0xb4],
        Material::Stone => [0x96, 0x92, 0x8a],
        Material::Brick => [0x9c, 0x59, 0x42],
        Material::Wood => [0x80, 0x5c, 0x3b],
        Material::Cobbles => [0x82, 0x7e, 0x77],
        Material::Earth => [0x86, 0x70, 0x58],
        Material::Grass => [0x62, 0x7c, 0x3e],
        Material::Snow => [0xe6, 0xec, 0xf2],
        Material::Sand => [0xcf, 0xb8, 0x8c],
        Material::Water => [0x2f, 0x4d, 0x5e],
        Material::Leaves => [0x4a, 0x68, 0x30],
        Material::Tiles => [0x8c, 0x4c, 0x39],
        Material::Metal => [0x8a, 0x8e, 0x94],
        Material::Cloth => [0x8a, 0x3f, 0x3c],
    })
}

/// The paint at a place on the surface, in metres. `grain` is the width of one pixel there: a
/// pattern finer than that would only flicker, and is left out.
pub(crate) fn paint(material: Material, colour: Vec3, at: Vec2, grain: f32) -> Paint {
    // How much of a pattern of this size can be seen.
    let clear = |size: f32| (1.0 - grain / (size * 0.4)).clamp(0.0, 1.0);
    let fine = |size: f32, amount: f32| 1.0 + (noise(at / size) - 0.5) * amount * clear(size);
    let (tone, shine) = match material {
        Material::Plaster => (fine(0.6, 0.12) * fine(0.05, 0.06), 0.0),
        Material::Stone => {
            (rows(at, Vec2::new(0.55, 0.3), 0.014, 0.42, clear(0.09)) * fine(0.05, 0.22) * fine(0.9, 0.14), 0.05)
        }
        Material::Brick => (rows(at, Vec2::new(0.23, 0.075), 0.006, 1.25, clear(0.05)) * fine(0.03, 0.1), 0.02),
        Material::Tiles => (rows(at, Vec2::new(0.2, 0.17), 0.012, 0.4, clear(0.06)) * fine(0.04, 0.12), 0.08),
        Material::Wood => {
            let plank = (at.x / 0.17).floor();
            let edge = (at.x / 0.17 - plank - 0.5).abs() * 2.0;
            let gap = if edge > 0.93 { 1.0 - 0.6 * clear(0.04) } else { 1.0 };
            let grains = noise(Vec2::new(at.x / 0.012, at.y / 0.5 + plank * 7.0));
            ((0.8 + 0.4 * chance(plank, 3.0)) * gap * (1.0 + (grains - 0.5) * 0.34 * clear(0.03)), 0.08)
        }
        Material::Cobbles => {
            let (edge, stone) = cell(at / 0.17);
            let tone = (0.72 + 0.5 * stone) * (0.34 + 0.66 * (edge * 5.0).min(1.0));
            (0.86 + (tone - 0.86) * clear(0.1), 0.22)
        }
        Material::Earth => (fine(1.7, 0.36) * fine(0.16, 0.22) * fine(0.03, 0.2), 0.0),
        Material::Grass => (fine(2.4, 0.4) * fine(0.12, 0.42) * fine(0.02, 0.5), 0.0),
        Material::Snow => (fine(1.2, 0.08) * fine(0.1, 0.04), 0.1),
        Material::Sand => {
            let ripple = libm::sinf((at.y + noise(at / 0.7) * 0.4) * 38.0);
            (fine(1.4, 0.12) * (1.0 + 0.06 * ripple * clear(0.16)), 0.0)
        }
        Material::Water => (fine(0.5, 0.3) * fine(0.14, 0.2), 0.9),
        Material::Leaves => (fine(0.3, 0.7) * fine(0.07, 0.9), 0.05),
        Material::Metal => (fine(0.2, 0.12), 0.7),
        Material::Cloth => (fine(0.2, 0.14), 0.0),
    };
    Paint { colour: colour * tone, shine }
}

/// Blocks in rows, each row moved by half a block. `gap` is the joint in metres and `dark` its tone.
fn rows(at: Vec2, size: Vec2, gap: f32, dark: f32, clear: f32) -> f32 {
    let row = (at.y / size.y).floor();
    let along = at.x / size.x + if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
    let block = along.floor();
    let from_side = (0.5 - (along - block - 0.5).abs()) * size.x;
    let from_row = (0.5 - (at.y / size.y - row - 0.5).abs()) * size.y;
    let tone = 0.82 + 0.34 * chance(block, row);
    let joint = 1.0 - (from_side.min(from_row) / gap).min(1.0);
    1.0 + (tone + (dark - tone) * joint - 1.0) * clear
}

/// The distance to the edge of the nearest stone, and a number of that stone from 0 to 1.
fn cell(at: Vec2) -> (f32, f32) {
    let home = at.floor();
    let (mut first, mut second, mut stone) = (f32::MAX, f32::MAX, 0.0);
    for row in [-1.0, 0.0, 1.0] {
        for column in [-1.0, 0.0, 1.0] {
            let corner = home + Vec2::new(column, row);
            let own = chance(corner.x, corner.y);
            let middle = corner + Vec2::new(0.2 + 0.6 * own, 0.2 + 0.6 * chance(corner.y, corner.x + 31.0));
            let far = middle.distance_squared(at);
            if far < first {
                (first, second, stone) = (far, first, own);
            } else if far < second {
                second = far;
            }
        }
    }
    (second.sqrt() - first.sqrt(), stone)
}

/// Soft random hills from 0 to 1, one for each metre.
fn noise(at: Vec2) -> f32 {
    let home = at.floor();
    let part = at - home;
    let soft = part * part * (Vec2::splat(3.0) - 2.0 * part);
    let corner = |x: f32, y: f32| chance(home.x + x, home.y + y);
    let low = corner(0.0, 0.0) + (corner(1.0, 0.0) - corner(0.0, 0.0)) * soft.x;
    let high = corner(0.0, 1.0) + (corner(1.0, 1.0) - corner(0.0, 1.0)) * soft.x;
    low + (high - low) * soft.y
}

/// The same number from 0 to 1 every time for one cell.
#[expect(clippy::cast_possible_truncation, reason = "cells are whole numbers within a few thousand")]
#[expect(clippy::cast_sign_loss, reason = "the bits only have to differ from cell to cell")]
fn chance(x: f32, y: f32) -> f32 {
    let mut bits = (x as i32 as u32).wrapping_mul(0x9e37_79b1) ^ (y as i32 as u32).wrapping_mul(0x85eb_ca77);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x2c1b_3c6d);
    bits = (bits ^ (bits >> 12)).wrapping_mul(0x297a_2d39);
    bits ^= bits >> 15;
    f32::from(u16::try_from(bits >> 16).unwrap_or(0)) / 65535.0
}
