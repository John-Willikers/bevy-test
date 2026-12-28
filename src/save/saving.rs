//! Writes down the game as it is at the end of a frame.

use avian3d::prelude::Sleeping;
use bevy::{app::OnAppExitSystems, ecs::system::SystemParam, prelude::*};

use super::{Celebrated, format::*, storage::SaveFile};
use crate::{
    core::*,
    player::Player,
    shelving::{Landing, land_boxes},
    shop::PayForWork,
};

/// Seconds of play between two saves.
const INTERVAL: f32 = 60.0;

pub fn plugin(app: &mut App) {
    app.init_resource::<Celebrated>()
        .add_systems(
            OnExit(GameState::Won),
            |mut celebrated: ResMut<Celebrated>| celebrated.0 = true,
        )
        // At the end of the frame every item and box is in one place, and all
        // work is paid for.
        .add_systems(
            Last,
            (
                // There is no later frame in which they could land.
                land_boxes.run_if(on_message::<AppExit>).before(PayForWork),
                save_game.after(PayForWork),
            )
                .in_set(OnAppExitSystems),
        );
}

fn save_game(
    time: Res<Time>,
    state: Res<State<GameState>>,
    mut exits: MessageReader<AppExit>,
    mut purchases: MessageReader<UpgradeBought>,
    landing: Query<(), With<Landing>>,
    game: Game,
    mut file: ResMut<SaveFile>,
    mut seconds: Local<f32>,
    mut is_due: Local<bool>,
) {
    let exits = exits.read().count() > 0;
    let bought = purchases.read().count() > 0;
    match state.get() {
        // There is no game yet, or only a part of it.
        GameState::Menu | GameState::Loading => return,
        GameState::Playing | GameState::Shopping => *seconds += time.delta_secs(),
        GameState::Paused => *is_due |= state.is_changed(),
        GameState::Won => {}
    }
    *is_due |= bought || *seconds >= INTERVAL;
    // A box on its way to a shelf isn't paid for yet. It lands in a moment.
    if !exits && (!*is_due || !landing.is_empty()) {
        return;
    }
    *is_due = false;
    *seconds = 0.0;
    // Never replace a good save by one that can't be loaded.
    let saved = game
        .describe()
        .and_then(|saved| saved.check().map(|()| saved))
        .and_then(|saved| file.write(&saved));
    match saved {
        Ok(()) => debug!("The game is saved"),
        Err(error) => error!("The game couldn't be saved: {error}"),
    }
}

type LooseItem = (&'static Item, &'static Transform, Has<Sleeping>);

/// Everything that is saved.
#[derive(SystemParam)]
struct Game<'w, 's> {
    play_time: Res<'w, PlayTime>,
    wallet: Res<'w, Wallet>,
    levels: Res<'w, UpgradeLevels>,
    basket: Res<'w, Basket>,
    carried_box: Res<'w, CarriedBox>,
    celebrated: Res<'w, Celebrated>,
    player: Single<'w, 's, (&'static Player, &'static Transform)>,
    items: Query<'w, 's, &'static Item>,
    loose_items: Query<'w, 's, LooseItem, (Without<Carried>, Without<Packed>)>,
    boxes: Query<'w, 's, (Entity, &'static PackingBox)>,
    station_slots: Query<'w, 's, &'static StationSlot>,
    pallet_spots: Query<'w, 's, &'static PalletSpot>,
    box_spots: Query<'w, 's, &'static BoxSpot>,
    shelves: Query<'w, 's, &'static Shelf>,
}

impl Game<'_, '_> {
    fn describe(&self) -> Result<SavedGame, String> {
        let (player, feet) = *self.player;
        let kind_of = |item: &Entity| self.items.get(*item).map(|item| item.kind.0);
        Ok(SavedGame {
            version: VERSION,
            play_time: self.play_time.0,
            coins: self.wallet.coins,
            upgrades: SavedUpgrades {
                station: self.levels.station,
                basket: self.levels.basket,
                shoes: self.levels.shoes,
            },
            player: SavedPlayer {
                position: feet.translation.to_array(),
                yaw: player.yaw,
                pitch: player.pitch,
            },
            celebrated: self.celebrated.0,
            basket: SavedBasket {
                items: self
                    .basket
                    .items
                    .iter()
                    .map(kind_of)
                    .collect::<Result<_, _>>()
                    .map_err(|error| error.to_string())?,
                selected: self.basket.selected,
            },
            boxes: self
                .boxes
                .iter()
                .map(|(entity, packing_box)| {
                    Ok(SavedBox {
                        kind: packing_box.kind.map(|kind| kind.0),
                        items: packing_box.items.len(),
                        taped: packing_box.taped,
                        place: self.place_of(entity).ok_or("a box is nowhere")?,
                    })
                })
                .collect::<Result<_, String>>()?,
            loose_items: self
                .loose_items
                .iter()
                .map(|(item, at, at_rest)| describe_loose_item(item.kind, at, at_rest))
                .collect(),
        })
    }

    fn place_of(&self, packing_box: Entity) -> Option<SavedPlace> {
        let packing_box = Some(packing_box);
        if self.carried_box.0 == packing_box {
            return Some(SavedPlace::Arms);
        }
        let slot = self
            .station_slots
            .iter()
            .find(|slot| slot.packing_box == packing_box)
            .map(|slot| SavedPlace::Station(slot.index));
        let pallet = || {
            self.pallet_spots
                .iter()
                .find(|spot| spot.packing_box == packing_box)
                .map(|spot| SavedPlace::Pallet(spot.index))
        };
        let shelf = || {
            let spot = self
                .box_spots
                .iter()
                .find(|spot| spot.packing_box == packing_box)?;
            let shelf = self.shelves.get(spot.shelf).ok()?;
            Some(SavedPlace::Shelf {
                department: shelf.department.index() as u8,
                shelf: shelf.index,
                level: spot.level,
            })
        };
        slot.or_else(pallet).or_else(shelf)
    }
}

fn describe_loose_item(kind: ItemKind, at: &Transform, at_rest: bool) -> SavedItem {
    // An item that physics has lost altogether goes below the floor, from
    // where it is brought back.
    let at = if at.is_finite() {
        *at
    } else {
        Transform::from_translation(super::LOST)
    };
    SavedItem {
        kind: kind.0,
        position: at.translation.to_array(),
        rotation: at.rotation.normalize().to_array(),
        at_rest,
    }
}
