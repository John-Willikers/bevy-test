//! What is in a save file, and which files make sense.
//!
//! Entity ids change between runs, so everything is described by kind and by
//! place. Kinds and departments are numbers in the order of the catalogue:
//! changing that order, or anything else here, needs a new [`VERSION`].

use std::{collections::HashSet, time::Duration};

use serde::{Deserialize, Serialize};

use crate::{
    catalogue::KIND_COUNT,
    core::*,
    shop::{Effect, Upgrade},
    warehouse::{PALLET_SPOTS, SHELF_LEVELS, SHELVES_PER_AREA},
};

pub const VERSION: u32 = 1;

/// More than anyone plays, and far from overflowing.
const LONGEST_PLAY_TIME: Duration = Duration::from_secs(100 * 365 * 24 * 3600);

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SavedGame {
    pub version: u32,
    pub play_time: Duration,
    pub coins: u32,
    pub upgrades: SavedUpgrades,
    pub player: SavedPlayer,
    /// The player has closed the win screen.
    pub celebrated: bool,
    pub basket: SavedBasket,
    pub boxes: Vec<SavedBox>,
    /// The items that are neither in the basket nor in a box.
    pub loose_items: Vec<SavedItem>,
}

/// The levels of [`UpgradeLevels`].
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct SavedUpgrades {
    pub station: u8,
    pub basket: u8,
    pub shoes: u8,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct SavedPlayer {
    /// Where the feet are.
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SavedBasket {
    /// The kinds of the items, in order.
    pub items: Vec<u8>,
    pub selected: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct SavedBox {
    /// `None` while it is empty.
    pub kind: Option<u8>,
    pub items: usize,
    pub taped: bool,
    pub place: SavedPlace,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SavedPlace {
    /// The player's arms.
    Arms,
    /// The index of a [`StationSlot`].
    Station(u8),
    /// The index of a [`PalletSpot`].
    Pallet(u8),
    Shelf {
        department: u8,
        shelf: u8,
        level: u8,
    },
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct SavedItem {
    pub kind: u8,
    pub position: [f32; 3],
    /// A quaternion.
    pub rotation: [f32; 4],
    /// It lies still, and hasn't just been dropped or pushed.
    pub at_rest: bool,
}

impl SavedGame {
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|error| error.to_string())
    }

    /// Reads a file and makes sure that the game can go on from it.
    pub fn from_json(json: &[u8]) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }
        // Other versions may look different altogether.
        let header: Header = serde_json::from_slice(json).map_err(|error| error.to_string())?;
        if header.version != VERSION {
            return Err(format!("version {} is unknown", header.version));
        }
        let saved: Self = serde_json::from_slice(json).map_err(|error| error.to_string())?;
        saved.check()?;
        Ok(saved)
    }

    pub fn levels(&self) -> UpgradeLevels {
        let SavedUpgrades {
            station,
            basket,
            shoes,
        } = self.upgrades;
        UpgradeLevels {
            station,
            basket,
            shoes,
        }
    }

    /// All boxes are on the shelves.
    pub fn is_finished(&self) -> bool {
        let is_shelved = |it: &&SavedBox| matches!(it.place, SavedPlace::Shelf { .. });
        self.boxes.iter().filter(is_shelved).count() == KIND_COUNT
    }

    /// Checks the rules of the game, so a damaged file can't make it
    /// impossible to finish.
    pub fn check(&self) -> Result<(), String> {
        ensure(
            self.play_time <= LONGEST_PLAY_TIME,
            "the play time is too long",
        )?;
        let levels = self.levels();
        for kind in UpgradeKind::ALL {
            ensure(
                levels.get(kind) as usize <= Upgrade::of(kind).levels.len(),
                "an upgrade level is too high",
            )?;
        }
        let SavedPlayer {
            position,
            yaw,
            pitch,
        } = self.player;
        ensure(
            all_finite(&position) && all_finite(&[yaw, pitch]),
            "the player is nowhere",
        )?;
        self.check_basket(levels)?;
        self.check_boxes(levels)?;
        self.check_items()
    }

    fn check_basket(&self, levels: UpgradeLevels) -> Result<(), String> {
        let SavedBasket { items, selected } = &self.basket;
        let Effect::BasketCapacity(capacity) =
            Upgrade::of(UpgradeKind::Basket).effect(levels.basket)
        else {
            return Err("the basket has no capacity".into());
        };
        ensure(items.len() <= capacity, "the basket is too full")?;
        ensure(
            *selected < items.len().max(1),
            "the selected item doesn't exist",
        )
    }

    fn check_boxes(&self, levels: UpgradeLevels) -> Result<(), String> {
        let Effect::OpenBoxes(open_slots) =
            Upgrade::of(UpgradeKind::Station).effect(levels.station)
        else {
            return Err("the station has no slots".into());
        };
        ensure(self.boxes.len() <= KIND_COUNT, "there are too many boxes")?;
        let (mut kinds, mut places) = (HashSet::new(), HashSet::new());
        for SavedBox {
            kind,
            items,
            taped,
            place,
        } in &self.boxes
        {
            ensure(kind.is_some() == (*items > 0), "a box has no kind or items")?;
            ensure(*items <= BOX_CAPACITY, "a box is too full")?;
            ensure(!taped || *items == BOX_CAPACITY, "a taped box isn't full")?;
            ensure(places.insert(place), "two boxes are in the same place")?;
            if let Some(kind) = kind {
                ensure(kinds.insert(kind), "a kind has two boxes")?;
            }
            let (exists, needs_tape) = match *place {
                SavedPlace::Arms => (true, true),
                SavedPlace::Station(index) => (index < open_slots, false),
                SavedPlace::Pallet(index) => (index < PALLET_SPOTS, true),
                SavedPlace::Shelf {
                    department,
                    shelf,
                    level,
                } => (
                    shelf < SHELVES_PER_AREA
                        && level < SHELF_LEVELS
                        && kind.is_some_and(|kind| {
                            kind as usize / KINDS_PER_DEPARTMENT == department as usize
                        }),
                    true,
                ),
            };
            ensure(exists, "a box is in a place where it can't be")?;
            ensure(*taped || !needs_tape, "an open box left the station")?;
        }
        Ok(())
    }

    /// Every kind has to be there exactly 12 times, wherever the items are.
    fn check_items(&self) -> Result<(), String> {
        for item in &self.loose_items {
            let length = item.rotation.iter().map(|it| it * it).sum::<f32>();
            ensure(
                all_finite(&item.position) && (length - 1.0).abs() < 0.01,
                "a loose item is nowhere",
            )?;
        }
        let mut counts = [0; KIND_COUNT];
        let singles = self.basket.items.iter().map(|&kind| (kind, 1));
        let loose = self.loose_items.iter().map(|item| (item.kind, 1));
        let packed = self
            .boxes
            .iter()
            .filter_map(|packing_box| Some((packing_box.kind?, packing_box.items)));
        for (kind, count) in singles.chain(loose).chain(packed) {
            *counts
                .get_mut(kind as usize)
                .ok_or_else(|| format!("kind {kind} is unknown"))? += count;
        }
        for (kind, count) in counts.into_iter().enumerate() {
            if count != ITEMS_PER_KIND {
                return Err(format!("there are {count} items of kind {kind}"));
            }
        }
        Ok(())
    }
}

fn ensure(rule: bool, otherwise: &str) -> Result<(), String> {
    rule.then_some(()).ok_or_else(|| otherwise.into())
}

fn all_finite(numbers: &[f32]) -> bool {
    numbers.iter().all(|number| number.is_finite())
}

/// A game in which boxes are everywhere they can be.
#[cfg(test)]
pub fn example() -> SavedGame {
    let taped = |kind, place| SavedBox {
        kind: Some(kind),
        items: 12,
        taped: true,
        place,
    };
    let mut saved = SavedGame {
        version: VERSION,
        play_time: Duration::from_millis(3_725_250),
        coins: 35,
        upgrades: SavedUpgrades {
            station: 5,
            basket: 3,
            shoes: 2,
        },
        player: SavedPlayer {
            position: [2.5, 0.0, 6.25],
            yaw: 1.25,
            pitch: -0.5,
        },
        celebrated: false,
        basket: SavedBasket {
            // Two whole kinds: 24 items.
            items: (0..24).map(|index| 60 + index % 2).collect(),
            selected: 7,
        },
        boxes: vec![
            SavedBox {
                kind: Some(3),
                items: 5,
                taped: false,
                place: SavedPlace::Station(0),
            },
            SavedBox {
                kind: Some(4),
                items: 12,
                taped: false,
                place: SavedPlace::Station(2),
            },
            taped(5, SavedPlace::Station(7)),
            SavedBox {
                kind: None,
                items: 0,
                taped: false,
                place: SavedPlace::Station(4),
            },
            taped(20, SavedPlace::Arms),
            taped(95, SavedPlace::Pallet(5)),
            taped(
                30,
                SavedPlace::Shelf {
                    department: 2,
                    shelf: 1,
                    level: 5,
                },
            ),
        ],
        loose_items: Vec::new(),
    };
    // Everything else lies on the floor, in rows with a turn each.
    for kind in 0..KIND_COUNT as u8 {
        let used = saved.basket.items.iter().filter(|it| **it == kind).count()
            + (saved.boxes.iter())
                .filter(|it| it.kind == Some(kind))
                .map(|it| it.items)
                .sum::<usize>();
        for index in used..ITEMS_PER_KIND {
            let angle = 0.05 * kind as f32;
            saved.loose_items.push(SavedItem {
                kind,
                position: [-14.0 + 0.29 * kind as f32, 0.2, 4.0 + 0.4 * index as f32],
                rotation: [0.0, angle.sin(), 0.0, angle.cos()],
                at_rest: false,
            });
        }
    }
    saved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_survives_being_written_and_read() {
        let saved = example();
        let json = saved.to_json().unwrap();
        assert_eq!(SavedGame::from_json(json.as_bytes()), Ok(saved));
    }

    #[test]
    fn files_that_are_no_save_are_refused() {
        let json = example().to_json().unwrap();
        let newer = json.replacen("\"version\":1", "\"version\":2", 1);
        for damaged in ["", "soup", "{}", "[1]", &json[..json.len() / 2], &newer] {
            assert!(SavedGame::from_json(damaged.as_bytes()).is_err());
        }
        let error = SavedGame::from_json(b"{\"version\": 7}").unwrap_err();
        assert_eq!(error, "version 7 is unknown");
        let huge = json.replacen("\"yaw\":1.25", "\"yaw\":1e300", 1);
        assert_ne!(huge, json);
        assert!(SavedGame::from_json(huge.as_bytes()).is_err());
    }

    #[test]
    fn a_game_that_breaks_the_rules_is_refused() {
        type Damage = fn(&mut SavedGame);
        let damages: &[(&str, Damage)] = &[
            ("too long", |it| it.play_time = Duration::MAX),
            ("level is too high", |it| it.upgrades.station = 6),
            ("level is too high", |it| it.upgrades.basket = 4),
            ("level is too high", |it| it.upgrades.shoes = 4),
            ("player is nowhere", |it| it.player.position[1] = f32::NAN),
            ("player is nowhere", |it| it.player.pitch = f32::INFINITY),
            ("basket is too full", |it| it.upgrades.basket = 2),
            ("selected item", |it| it.basket.selected = 24),
            ("too many boxes", |it| {
                let empty = it.boxes[3];
                it.boxes.extend([empty; 90]);
            }),
            ("no kind or items", |it| it.boxes[0].kind = None),
            ("no kind or items", |it| it.boxes[3].kind = Some(9)),
            ("box is too full", |it| it.boxes[1].items = 13),
            ("isn't full", |it| it.boxes[0].taped = true),
            ("same place", |it| it.boxes[0].place = it.boxes[1].place),
            ("two boxes", |it| it.boxes[0].kind = Some(4)),
            ("can't be", |it| it.upgrades.station = 4),
            ("can't be", |it| it.boxes[5].place = SavedPlace::Pallet(6)),
            // The shelves of another department, and no department at all.
            ("can't be", |it| move_to_shelf(it, 3, 0, 0)),
            ("can't be", |it| move_to_shelf(it, 8, 0, 0)),
            ("can't be", |it| move_to_shelf(it, 2, 2, 0)),
            ("can't be", |it| move_to_shelf(it, 2, 0, 6)),
            ("open box", |it| it.boxes[0].place = SavedPlace::Pallet(0)),
            ("open box", |it| it.boxes[4].taped = false),
            ("loose item is nowhere", |it| {
                it.loose_items[9].position[0] = f32::NEG_INFINITY;
            }),
            ("loose item is nowhere", |it| {
                it.loose_items[9].rotation = [0.0; 4];
            }),
            ("loose item is nowhere", |it| {
                it.loose_items[9].rotation[2] = f32::NAN;
            }),
            ("kind 96 is unknown", |it| it.basket.items[0] = 96),
            ("kind 200 is unknown", |it| it.loose_items[0].kind = 200),
            ("kind 96 is unknown", |it| it.boxes[0].kind = Some(96)),
            ("there are 11 items", |it| {
                it.loose_items.pop();
            }),
            ("there are 13 items", |it| {
                it.loose_items.push(it.loose_items[0]);
            }),
            ("there are 11 items", |it| it.boxes[0].items -= 1),
        ];
        assert_eq!(example().check(), Ok(()));
        for (index, (expected, damage)) in damages.iter().enumerate() {
            let mut saved = example();
            damage(&mut saved);
            let error = saved.check().expect_err(expected);
            assert!(error.contains(expected), "{index}: {error}");
        }
    }

    fn move_to_shelf(saved: &mut SavedGame, department: u8, shelf: u8, level: u8) {
        saved.boxes[6].place = SavedPlace::Shelf {
            department,
            shelf,
            level,
        };
    }
}
