//! Decides where every item starts, without spawning anything. The same seed
//! and floor always give the same layout.

use bevy::prelude::*;

use super::random::Random;
use crate::core::{ITEMS_PER_KIND, ItemKind, OpenFloor};

/// How many of a kind's items lie in the same part of the room. The rest can
/// be anywhere. Higher makes the game easier.
const NEARBY_PER_KIND: usize = 8;
/// The radius of that part of the room.
const NEARBY_RADIUS: f32 = 6.0;

/// The share of all items that lies in heaps.
const HEAP_SHARE: f32 = 0.6;
/// The fewest and most heaps.
const HEAPS: [usize; 2] = [15, 20];
const HEAP_RADIUS: f32 = 0.75;
/// Between the middles of two heaps.
const HEAP_SPACING: f32 = 4.0;
/// More would make a heap look sorted.
const MAX_OF_A_KIND_IN_HEAP: usize = 2;
const MAX_DEPARTMENT_SHARE: f32 = 0.3;

/// No item starts closer to the player than this.
const CLEAR_RADIUS: f32 = 1.8;

/// Between the item and the floor or the items below it.
const GAP: f32 = 0.02;

/// One item of the mess.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub kind: ItemKind,
    /// A little above the floor, or above the items placed before it, and
    /// never overlapping any of them.
    pub transform: Transform,
}

struct Heap {
    middle: Vec2,
    size: usize,
    kinds: Vec<ItemKind>,
}

impl Heap {
    fn has_room_for(&self, kind: ItemKind) -> bool {
        let count = |same: fn(ItemKind, ItemKind) -> bool| {
            self.kinds
                .iter()
                .filter(|other| same(**other, kind))
                .count()
        };
        self.kinds.len() < self.size
            && count(|a, b| a == b) < MAX_OF_A_KIND_IN_HEAP
            && (count(|a, b| a.department() == b.department()) as f32)
                < MAX_DEPARTMENT_SHARE * self.size as f32
    }
}

/// Lays out [`ITEMS_PER_KIND`] items of every kind, away from the player.
pub fn random_mess(seed: u64, floor: &OpenFloor, player: Vec2) -> Vec<Placement> {
    let mut random = Random::new(seed);
    let spots = Spots { floor, player };
    let mut heaps = place_heaps(&mut random, &spots);

    let mut stack = Stack::default();
    let mut anywhere = Vec::new();
    for kind in ItemKind::all() {
        let home = spots.anywhere(&mut random);
        for _ in 0..NEARBY_PER_KIND {
            let heap = heaps
                .iter_mut()
                .filter(|heap| heap.middle.distance(home) < NEARBY_RADIUS)
                .filter(|heap| heap.has_room_for(kind))
                .max_by_key(|heap| heap.size - heap.kinds.len());
            match heap {
                Some(heap) if random.unit() < HEAP_SHARE => heap.kinds.push(kind),
                _ => {
                    let point = spots.near(&mut random, home, NEARBY_RADIUS);
                    stack.put(&mut random, kind, &[point]);
                }
            }
        }
        anywhere.extend([kind; ITEMS_PER_KIND - NEARBY_PER_KIND]);
    }

    // The others mix up the heaps until those have their size.
    random.shuffle(&mut anywhere);
    for kind in anywhere {
        let heap = heaps
            .iter_mut()
            .filter(|heap| heap.has_room_for(kind))
            .max_by_key(|heap| heap.size - heap.kinds.len());
        match heap {
            Some(heap) => heap.kinds.push(kind),
            None => {
                let point = spots.anywhere(&mut random);
                stack.put(&mut random, kind, &[point]);
            }
        }
    }

    for heap in &mut heaps {
        random.shuffle(&mut heap.kinds);
        for kind in &heap.kinds {
            // Some choice keeps the heap from starting as a tower.
            let points: [Vec2; 3] =
                std::array::from_fn(|_| spots.near(&mut random, heap.middle, HEAP_RADIUS));
            stack.put(&mut random, *kind, &points);
        }
    }
    stack.placements
}

/// Chooses the heaps' middles and sizes; they are filled later.
fn place_heaps(random: &mut Random, spots: &Spots) -> Vec<Heap> {
    let [fewest, most] = HEAPS;
    let count = fewest + random.below(most - fewest + 1);
    let mut heaps: Vec<Heap> = Vec::new();
    while heaps.len() < count {
        let middle = spots.anywhere(random);
        let apart = |other: Vec2, distance| middle.distance(other) >= distance;
        // Squeezed against a wall, it would become a tower.
        let has_space = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
            .iter()
            .all(|side| spots.is_free(middle + side * HEAP_RADIUS));
        if has_space
            && apart(spots.player, CLEAR_RADIUS + HEAP_RADIUS)
            && heaps.iter().all(|heap| apart(heap.middle, HEAP_SPACING))
        {
            heaps.push(Heap {
                middle,
                size: 0,
                kinds: Vec::new(),
            });
        }
    }

    let weights: Vec<f32> = heaps.iter().map(|_| 0.7 + 0.6 * random.unit()).collect();
    let items = HEAP_SHARE * (ItemKind::all().count() * ITEMS_PER_KIND) as f32;
    let scale = items / weights.iter().sum::<f32>();
    for (heap, weight) in heaps.iter_mut().zip(weights) {
        heap.size = (weight * scale).round() as usize;
    }
    heaps
}

/// The points of the floor where items may lie.
struct Spots<'a> {
    floor: &'a OpenFloor,
    player: Vec2,
}

impl Spots<'_> {
    fn is_free(&self, point: Vec2) -> bool {
        self.floor.areas.iter().any(|area| area.contains(point))
            && point.distance(self.player) >= CLEAR_RADIUS
    }

    fn anywhere(&self, random: &mut Random) -> Vec2 {
        loop {
            let point = open_spot(random, self.floor);
            if self.is_free(point) {
                return point;
            }
        }
    }

    /// `middle` has to be free itself.
    fn near(&self, random: &mut Random, middle: Vec2, radius: f32) -> Vec2 {
        loop {
            let distance = radius * random.unit().sqrt();
            let point = middle + Vec2::from_angle(random.angle()) * distance;
            if self.is_free(point) {
                return point;
            }
        }
    }
}

/// A random point of the open floor, each square metre as likely.
pub fn open_spot(random: &mut Random, floor: &OpenFloor) -> Vec2 {
    let size = |area: &Rect| area.size().element_product();
    let mut left = random.unit() * floor.areas.iter().map(size).sum::<f32>();
    let area = floor
        .areas
        .iter()
        .find(|area| {
            left -= size(area);
            left < 0.0
        })
        .or(floor.areas.last())
        .expect("the warehouse has open floor");
    area.min + area.size() * Vec2::new(random.unit(), random.unit())
}

/// The items placed so far.
#[derive(Default)]
struct Stack {
    placements: Vec<Placement>,
    /// The middle and half the size of the upright block around each item.
    blocks: Vec<(Vec3, Vec3)>,
}

impl Stack {
    /// Turns an item any way round and puts it as low as it can start, at the
    /// best of the points.
    fn put(&mut self, random: &mut Random, kind: ItemKind, points: &[Vec2]) {
        let rotation = random.rotation();
        let half = half_extents(kind, rotation);
        let middle = points
            .iter()
            .map(|point| Vec3::new(point.x, self.top(*point, half) + GAP + half.y, point.y))
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .expect("there is a point to choose");
        self.blocks.push((middle, half));
        self.placements.push(Placement {
            kind,
            transform: Transform::from_translation(middle).with_rotation(rotation),
        });
    }

    /// How high the items reach below a block at this point.
    fn top(&self, point: Vec2, half: Vec3) -> f32 {
        self.blocks
            .iter()
            .filter(|(other, other_half)| {
                let apart = (point - other.xz()).abs();
                apart.cmplt((half + other_half).xz()).all()
            })
            .map(|(other, other_half)| other.y + other_half.y)
            .fold(0.0, f32::max)
    }
}

/// Half the size of the upright block around a turned item.
fn half_extents(kind: ItemKind, rotation: Quat) -> Vec3 {
    let half = kind.def().size / 2.0;
    let turn = Mat3::from_quat(rotation);
    turn.x_axis.abs() * half.x + turn.y_axis.abs() * half.y + turn.z_axis.abs() * half.z
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::*;
    use crate::core::{Department, KINDS_PER_DEPARTMENT};

    const PLAYER: Vec2 = Vec2::new(0.0, 5.0);
    const SEEDS: std::ops::Range<u64> = 0..20;

    fn floor() -> OpenFloor {
        OpenFloor {
            areas: vec![
                Rect::new(-19.0, -14.0, 19.0, -2.0),
                Rect::new(-19.0, 2.0, 19.0, 14.0),
                Rect::new(8.0, -2.0, 8.1, 2.0),
            ],
        }
    }

    fn mess(seed: u64) -> Vec<Placement> {
        random_mess(seed, &floor(), PLAYER)
    }

    #[test]
    fn there_are_twelve_of_each_kind() {
        for seed in SEEDS {
            let mut counts = HashMap::new();
            for item in mess(seed) {
                *counts.entry(item.kind).or_insert(0) += 1;
            }
            assert_eq!(counts.len(), Department::COUNT * KINDS_PER_DEPARTMENT);
            assert!(counts.values().all(|count| *count == ITEMS_PER_KIND));
        }
    }

    #[test]
    fn the_seed_decides_the_layout() {
        assert_eq!(mess(7), mess(7));
        assert_ne!(mess(7), mess(8));
    }

    #[test]
    fn items_start_low_on_the_open_floor_and_apart() {
        for seed in SEEDS {
            let mess = mess(seed);
            for (i, item) in mess.iter().enumerate() {
                let at = item.transform.translation;
                let half = half_extents(item.kind, item.transform.rotation);
                assert!(floor().areas.iter().any(|area| area.contains(at.xz())));
                assert!(at.xz().distance(PLAYER) >= CLEAR_RADIUS);
                assert!(at.y < 2.0, "an item starts at {at}");
                for other in &mess[..i] {
                    let other_half = half_extents(other.kind, other.transform.rotation);
                    let apart = (at - other.transform.translation).abs();
                    assert!(
                        apart.cmpge(half + other_half).any(),
                        "two items overlap at {at}"
                    );
                }
            }
        }
    }

    #[test]
    fn heaps_hold_the_agreed_share_and_are_mixed() {
        for seed in SEEDS {
            let mess = mess(seed);
            // Heaps are the last to be placed, one after the other.
            let share = (HEAP_SHARE * mess.len() as f32) as usize;
            let heaped = &mess[mess.len() - share..];
            let crowded = heaped
                .iter()
                .filter(|item| neighbours(&mess, item) >= 10)
                .count();
            assert!(
                crowded * 10 > share * 9,
                "{crowded} of {share} are in heaps"
            );

            for item in heaped {
                let near = near(&mess, item, HEAP_RADIUS);
                let departments: HashSet<_> = near.iter().map(|kind| kind.department()).collect();
                // Only around the middle of a heap.
                if near.len() >= 25 {
                    assert!(departments.len() >= 4, "only {departments:?} in a heap");
                }
            }
        }
    }

    fn near(mess: &[Placement], item: &Placement, radius: f32) -> Vec<ItemKind> {
        let at = item.transform.translation.xz();
        mess.iter()
            .filter(|other| other.transform.translation.xz().distance(at) < radius)
            .map(|other| other.kind)
            .collect()
    }

    fn neighbours(mess: &[Placement], item: &Placement) -> usize {
        near(mess, item, 2.0 * HEAP_RADIUS).len() - 1
    }

    #[test]
    fn most_of_a_kind_lies_in_one_part_of_the_room() {
        for seed in SEEDS {
            let mess = mess(seed);
            for kind in ItemKind::all() {
                let most = mess
                    .iter()
                    .filter(|item| item.kind == kind)
                    .map(|item| {
                        near(&mess, item, 2.0 * (NEARBY_RADIUS + HEAP_RADIUS))
                            .into_iter()
                            .filter(|other| *other == kind)
                            .count()
                    })
                    .max();
                assert!(most >= Some(NEARBY_PER_KIND), "{} is all over", kind.name());
            }
        }
    }
}
