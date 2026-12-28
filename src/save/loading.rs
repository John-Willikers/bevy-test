//! Puts the saved game back, behind the loading cover.

use std::{collections::HashMap, f32::consts::TAU};

use avian3d::prelude::*;
use bevy::{ecs::system::RunSystemOnce, prelude::*};

use super::{Celebrated, LOST, LoadedGame, format::*};
use crate::{
    core::*,
    models::{ItemAssets, spawn_item},
    packing::restore_packing_box,
    player::{MAX_PITCH, Player, START},
    shelving::{BoxPlace, PutBox},
    shop::apply_upgrades,
    warehouse::{PackingBoxAssets, ROOM},
};

/// Frames until physics knows the boxes and the whole table, so that the loose
/// items on them don't fall through.
const HEAD_START: u32 = 3;
/// Seconds of game time until physics has found out which items touch, and
/// those that were at rest can sleep again. Any earlier, it would wake them;
/// much later, the heaps would have moved a little.
const TIME_TO_JOIN: f32 = 0.04;
/// Items that were falling get this many seconds of game time to land.
const LONGEST_SETTLING: f32 = 6.0;

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(GameState::Loading),
        restore.run_if(resource_equals(GameStart::SavedGame)),
    )
    .add_systems(
        Update,
        (put_loose_items_back, start_playing)
            .chain()
            .run_if(in_state(GameState::Loading))
            .run_if(resource_exists::<Returning>),
    );
}

/// The game is being put back.
#[derive(Resource)]
struct Returning {
    /// Those that aren't in the room yet.
    loose_items: Vec<SavedItem>,
    frames: u32,
    /// The items that were at rest, until they are again.
    resting: Vec<Entity>,
    /// Seconds since the items are there.
    settling: f32,
    /// Where the game goes on.
    next: GameState,
}

/// Puts everything back but the loose items.
fn restore(world: &mut World) {
    let Some(LoadedGame(saved)) = world.remove_resource() else {
        error!("There is no saved game to continue");
        world.insert_resource(SaveStatus::None);
        world
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Menu);
        return;
    };

    // First, so that the station and the basket are large enough.
    world.insert_resource(saved.levels());
    if let Err(error) = world.run_system_cached(apply_upgrades) {
        error!("The upgrades couldn't be applied: {error}");
    }
    world.insert_resource(Wallet { coins: saved.coins });
    world.insert_resource(PlayTime(saved.play_time));
    world.insert_resource(Celebrated(saved.celebrated));

    let mut progress = Progress::default();
    for department in Department::ALL {
        let tally = progress.department_mut(department);
        tally.items_total = KINDS_PER_DEPARTMENT * ITEMS_PER_KIND;
        tally.boxes_total = KINDS_PER_DEPARTMENT;
    }
    world.insert_resource(progress);

    let systems = [
        world.run_system_once_with(place_player, saved.player),
        world.run_system_once_with(fill_basket, saved.basket.clone()),
        world.run_system_once_with(put_boxes_back, saved.boxes.clone()),
    ];
    for error in systems.into_iter().filter_map(Result::err) {
        error!("A part of the saved game is missing: {error}");
    }

    // The player may have quit on the win screen, or even just before it.
    let next = if saved.is_finished() && !saved.celebrated {
        GameState::Won
    } else {
        GameState::Playing
    };
    world.insert_resource(Returning {
        loose_items: saved.loose_items,
        frames: 0,
        resting: Vec::new(),
        settling: 0.0,
        next,
    });
}

fn place_player(In(saved): In<SavedPlayer>, player: Single<(&mut Player, &mut Transform)>) {
    let (mut player, mut feet) = player.into_inner();
    let position = Vec3::from(saved.position);
    let in_room =
        position.xz().abs().cmplt(ROOM.xz() / 2.0).all() && (-0.1..ROOM.y).contains(&position.y);
    feet.translation = if in_room { position } else { START };
    player.yaw = saved.yaw.rem_euclid(TAU);
    player.pitch = saved.pitch.clamp(-MAX_PITCH, MAX_PITCH);
    player.velocity = Vec3::ZERO;
}

fn fill_basket(
    In(saved): In<SavedBasket>,
    mut commands: Commands,
    assets: Res<ItemAssets>,
    mut basket: ResMut<Basket>,
) {
    for kind in saved.items {
        let item = spawn_item(&mut commands, &assets, ItemKind(kind), hidden());
        if basket.add(item) {
            commands.entity(item).insert(Carried);
        }
    }
    basket.selected = saved.selected;
}

/// Items that end up in the basket or a box start under the floor.
fn hidden() -> Transform {
    Transform::from_translation(LOST)
}

fn put_boxes_back(
    In(boxes): In<Vec<SavedBox>>,
    mut commands: Commands,
    item_assets: Res<ItemAssets>,
    box_assets: Res<PackingBoxAssets>,
    station_slots: Query<(Entity, &StationSlot)>,
    pallet_spots: Query<(Entity, &PalletSpot)>,
    box_spots: Query<(Entity, &BoxSpot)>,
    shelves: Query<&Shelf>,
    transforms: Query<&Transform>,
) {
    let slots = station_slots
        .iter()
        .map(|(entity, slot)| (SavedPlace::Station(slot.index), entity));
    let spots = pallet_spots
        .iter()
        .map(|(entity, spot)| (SavedPlace::Pallet(spot.index), entity));
    let on_shelves = box_spots.iter().filter_map(|(entity, spot)| {
        let shelf = shelves.get(spot.shelf).ok()?;
        let place = SavedPlace::Shelf {
            department: shelf.department.index() as u8,
            shelf: shelf.index,
            level: spot.level,
        };
        Some((place, entity))
    });
    let places: HashMap<SavedPlace, Entity> = slots.chain(spots).chain(on_shelves).collect();

    for saved in boxes {
        let place = match saved.place {
            SavedPlace::Arms => BoxPlace::Arms,
            // Files with other places are refused.
            place => match places.get(&place) {
                Some(&entity) => BoxPlace::At(entity),
                None => {
                    error!("There is no {place:?} for a box");
                    continue;
                }
            },
        };
        let at = match place {
            BoxPlace::At(entity) => transforms.get(entity).copied().unwrap_or_default(),
            BoxPlace::Arms => hidden(),
        };
        let kind = saved.kind.map(ItemKind);
        let items: Vec<Entity> = kind
            .into_iter()
            .flat_map(|kind| std::iter::repeat_n(kind, saved.items))
            .map(|kind| spawn_item(&mut commands, &item_assets, kind, at))
            .collect();
        let packing_box =
            restore_packing_box(&mut commands, &box_assets, at, kind, &items, saved.taped);
        commands.queue(PutBox { packing_box, place });
    }
}

fn put_loose_items_back(
    mut commands: Commands,
    assets: Res<ItemAssets>,
    mut returning: ResMut<Returning>,
) {
    returning.frames += 1;
    if returning.frames != HEAD_START {
        return;
    }
    for item in std::mem::take(&mut returning.loose_items) {
        let position = Vec3::from(item.position);
        // A number that is much too large would upset physics.
        let position = if position.abs().max_element() < 100.0 {
            position
        } else {
            LOST
        };
        let rotation = Quat::from_array(item.rotation).normalize();
        let at = Transform::from_translation(position).with_rotation(rotation);
        let entity = spawn_item(&mut commands, &assets, ItemKind(item.kind), at);
        if item.at_rest {
            returning.resting.push(entity);
        }
    }
}

fn start_playing(
    mut commands: Commands,
    time: Res<Time>,
    mut returning: ResMut<Returning>,
    moving: Query<
        Entity,
        (
            With<Item>,
            With<RigidBody>,
            Without<Carried>,
            Without<Sleeping>,
        ),
    >,
    mut next: ResMut<NextState<GameState>>,
) {
    if returning.frames <= HEAD_START {
        return;
    }
    returning.settling += time.delta_secs();
    if returning.settling < TIME_TO_JOIN {
        return;
    }
    if !returning.resting.is_empty() {
        for item in returning.resting.drain(..) {
            commands.entity(item).insert(Sleeping);
        }
        return;
    }
    if moving.is_empty() || returning.settling >= LONGEST_SETTLING {
        for item in &moving {
            commands.entity(item).insert(Sleeping);
        }
        info!("The saved game took {:.1} s to settle", returning.settling);
        next.set(returning.next);
        commands.remove_resource::<Returning>();
    }
}
