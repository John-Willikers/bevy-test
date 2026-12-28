//! The contract the game's areas share: states, components, resources and
//! messages. Areas talk to each other only through what is defined here.

// Each area starts using its part of the contract when it is built.
#![allow(dead_code)]

use std::time::Duration;

use bevy::prelude::*;

/// A full box holds this many items, all of one kind.
pub const BOX_CAPACITY: usize = 12;
/// Kinds, and so boxes, in each department.
pub const KINDS_PER_DEPARTMENT: usize = 12;
/// How many of each kind there are in the warehouse: exactly one full box.
pub const ITEMS_PER_KIND: usize = BOX_CAPACITY;
/// Open boxes at the packing station before any upgrade.
pub const STARTING_OPEN_SLOTS: u8 = 3;
/// Open boxes at the fully upgraded packing station.
pub const MAX_OPEN_SLOTS: u8 = 8;
/// Items the basket holds before any upgrade.
pub const STARTING_BASKET_CAPACITY: usize = 12;

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<GameStart>()
            .init_resource::<Basket>()
            .init_resource::<CarriedBox>()
            .init_resource::<Progress>()
            .init_resource::<Wallet>()
            .init_resource::<UpgradeLevels>()
            .init_resource::<PackingStation>()
            .init_resource::<WalkSpeed>()
            .init_resource::<PlayTime>()
            .add_message::<ItemPickedUp>()
            .add_message::<ItemPacked>()
            .add_message::<ItemRejected>()
            .add_message::<BoxFilled>()
            .add_message::<BoxTaped>()
            .add_message::<BoxShelved>()
            .add_message::<BoxRejected>()
            .add_message::<DepartmentCompleted>()
            .add_message::<CoinsEarned>()
            .add_message::<UpgradeBought>()
            .add_message::<PurchaseRefused>();
    }
}

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Reflect)]
pub enum GameState {
    #[default]
    Menu,
    /// Items are put on the floor, as [`GameStart`] says, behind a cover.
    /// Leads to `Playing` once that is done.
    Loading,
    Playing,
    Shopping,
    Paused,
    Won,
}

/// What [`GameState::Loading`] puts on the floor. Set it before entering the
/// state.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Reflect)]
#[reflect(Resource)]
pub enum GameStart {
    /// The spawning area makes a random mess, sets the totals in [`Progress`]
    /// and enters `Playing` when the items have settled.
    #[default]
    NewMess,
    /// Whoever sets this puts the items back, restores the progress and
    /// enters `Playing`. The spawning area only keeps the cover up.
    SavedGame,
}

// ---------------------------------------------------------------------------
// Departments and items

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect)]
pub enum Department {
    Produce,
    Bakery,
    Pantry,
    Drinks,
    Kitchen,
    BathroomCleaning,
    Toys,
    StationeryGarden,
}

impl Department {
    pub const COUNT: usize = 8;

    /// Every department, in catalogue order.
    pub const ALL: [Self; Self::COUNT] = [
        Self::Produce,
        Self::Bakery,
        Self::Pantry,
        Self::Drinks,
        Self::Kitchen,
        Self::BathroomCleaning,
        Self::Toys,
        Self::StationeryGarden,
    ];

    /// Position in [`Department::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Produce => "Produce",
            Self::Bakery => "Bakery",
            Self::Pantry => "Pantry",
            Self::Drinks => "Drinks",
            Self::Kitchen => "Kitchen",
            Self::BathroomCleaning => "Bathroom & Cleaning",
            Self::Toys => "Toys",
            Self::StationeryGarden => "Stationery & Garden",
        }
    }

    /// The pastel used for the department's signs, tape and UI.
    pub const fn color(self) -> Color {
        match self {
            Self::Produce => Color::srgb(0.65, 0.87, 0.60),
            Self::Bakery => Color::srgb(0.97, 0.76, 0.55),
            Self::Pantry => Color::srgb(0.97, 0.90, 0.55),
            Self::Drinks => Color::srgb(0.58, 0.77, 0.96),
            Self::Kitchen => Color::srgb(0.96, 0.60, 0.57),
            Self::BathroomCleaning => Color::srgb(0.57, 0.88, 0.85),
            Self::Toys => Color::srgb(0.97, 0.67, 0.86),
            Self::StationeryGarden => Color::srgb(0.76, 0.69, 0.95),
        }
    }
}

/// An index into the catalogue. `catalogue.rs` adds the lookups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Reflect)]
pub struct ItemKind(pub u8);

/// One of the things to tidy up. Create items only through `spawn_item`.
#[derive(Component, Debug, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Item {
    pub kind: ItemKind,
}

/// The item is in the player's basket and out of the physics simulation.
#[derive(Component, Debug, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Carried;

/// The item is in a box and out of the physics simulation.
#[derive(Component, Debug, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Packed {
    pub packing_box: Entity,
}

/// The first-person camera. There is always exactly one.
#[derive(Component, Debug, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct PlayerCamera;

// ---------------------------------------------------------------------------
// Boxes and the places they can be

#[derive(Component, Debug, Default, Clone, Reflect)]
#[reflect(Component)]
pub struct PackingBox {
    /// The kind that claimed the box. `None` while it is empty.
    pub kind: Option<ItemKind>,
    /// The packed items, in compartment order.
    pub items: Vec<Entity>,
    pub taped: bool,
}

impl PackingBox {
    pub fn is_full(&self) -> bool {
        self.items.len() >= BOX_CAPACITY
    }
}

/// A place for an open box at the packing station. Only the slots with an
/// index below [`PackingStation::open_slots`] are in use.
#[derive(Component, Debug, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct StationSlot {
    pub index: u8,
    pub packing_box: Option<Entity>,
}

/// A place on the pallet for a taped box that waits to be shelved.
#[derive(Component, Debug, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct PalletSpot {
    pub index: u8,
    pub packing_box: Option<Entity>,
}

/// `index` counts within the department.
#[derive(Component, Debug, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Shelf {
    pub department: Department,
    pub index: u8,
}

/// The place for one box on a shelf. Level 0 is the lowest.
#[derive(Component, Debug, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct BoxSpot {
    pub shelf: Entity,
    pub level: u8,
    pub packing_box: Option<Entity>,
}

/// Marks the place where the player can shop.
#[derive(Component, Debug, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct ShopCounter;

/// The parts of the floor where items can lie, as rectangles of world X and Z
/// that don't overlap. An item whose centre is inside one is clear of the
/// walls and everything that stands in the room, at every size of the station.
#[derive(Resource, Debug, Default, Clone, Reflect)]
#[reflect(Resource)]
pub struct OpenFloor {
    pub areas: Vec<Rect>,
}

// ---------------------------------------------------------------------------
// Play resources

#[derive(Resource, Debug, Clone, Reflect)]
#[reflect(Resource)]
pub struct Basket {
    pub items: Vec<Entity>,
    /// Index into `items`; 0 while the basket is empty.
    pub selected: usize,
    pub capacity: usize,
}

impl Default for Basket {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
            capacity: STARTING_BASKET_CAPACITY,
        }
    }
}

/// The taped box in the player's arms, if any.
#[derive(Resource, Debug, Default, Clone, Copy, Reflect)]
#[reflect(Resource)]
pub struct CarriedBox(pub Option<Entity>);

/// How far a department, or the whole game, has come.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Reflect)]
pub struct Tally {
    pub items_packed: usize,
    pub items_total: usize,
    pub boxes_shelved: usize,
    pub boxes_total: usize,
}

/// Counts are kept per department; [`Progress::overall`] adds them up, so the
/// two can't disagree. Totals start at 0 and are set when items are spawned.
#[derive(Resource, Debug, Default, Clone, Reflect)]
#[reflect(Resource)]
pub struct Progress {
    /// Indexed by [`Department::index`].
    departments: [Tally; Department::COUNT],
}

impl Progress {
    pub fn department(&self, department: Department) -> &Tally {
        &self.departments[department.index()]
    }

    pub fn department_mut(&mut self, department: Department) -> &mut Tally {
        &mut self.departments[department.index()]
    }

    pub fn overall(&self) -> Tally {
        self.departments
            .iter()
            .fold(Tally::default(), |sum, tally| Tally {
                items_packed: sum.items_packed + tally.items_packed,
                items_total: sum.items_total + tally.items_total,
                boxes_shelved: sum.boxes_shelved + tally.boxes_shelved,
                boxes_total: sum.boxes_total + tally.boxes_total,
            })
    }
}

/// How long the game has been played, without menus and pauses.
#[derive(Resource, Debug, Default, Clone, Copy, Reflect)]
#[reflect(Resource)]
pub struct PlayTime(pub Duration);

// ---------------------------------------------------------------------------
// Upgrade resources

#[derive(Resource, Debug, Default, Clone, Copy, Reflect)]
#[reflect(Resource)]
pub struct Wallet {
    pub coins: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect)]
pub enum UpgradeKind {
    Station,
    Basket,
    Shoes,
}

impl UpgradeKind {
    pub const ALL: [Self; 3] = [Self::Station, Self::Basket, Self::Shoes];
}

/// The level bought of each upgrade; 0 is not bought.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Reflect)]
#[reflect(Resource)]
pub struct UpgradeLevels {
    pub station: u8,
    pub basket: u8,
    pub shoes: u8,
}

impl UpgradeLevels {
    pub fn get(&self, kind: UpgradeKind) -> u8 {
        match kind {
            UpgradeKind::Station => self.station,
            UpgradeKind::Basket => self.basket,
            UpgradeKind::Shoes => self.shoes,
        }
    }

    pub fn get_mut(&mut self, kind: UpgradeKind) -> &mut u8 {
        match kind {
            UpgradeKind::Station => &mut self.station,
            UpgradeKind::Basket => &mut self.basket,
            UpgradeKind::Shoes => &mut self.shoes,
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, Reflect)]
#[reflect(Resource)]
pub struct PackingStation {
    /// From [`STARTING_OPEN_SLOTS`] to [`MAX_OPEN_SLOTS`].
    pub open_slots: u8,
}

impl Default for PackingStation {
    fn default() -> Self {
        Self {
            open_slots: STARTING_OPEN_SLOTS,
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, Reflect)]
#[reflect(Resource)]
pub struct WalkSpeed {
    pub multiplier: f32,
}

impl Default for WalkSpeed {
    fn default() -> Self {
        Self { multiplier: 1.0 }
    }
}

// ---------------------------------------------------------------------------
// Messages

#[derive(Message, Debug, Clone, Copy)]
pub struct ItemPickedUp {
    pub item: Entity,
    pub kind: ItemKind,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct ItemPacked {
    pub item: Entity,
    pub kind: ItemKind,
    pub packing_box: Entity,
    /// Items in the box, including this one: 1 to [`BOX_CAPACITY`].
    pub count: usize,
}

/// The box doesn't accept the item, which stays in the basket.
#[derive(Message, Debug, Clone, Copy)]
pub struct ItemRejected {
    pub item: Entity,
    pub packing_box: Entity,
}

/// The last item went in. The box can be taped now.
#[derive(Message, Debug, Clone, Copy)]
pub struct BoxFilled {
    pub packing_box: Entity,
    pub kind: ItemKind,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct BoxTaped {
    pub packing_box: Entity,
    pub kind: ItemKind,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct BoxShelved {
    pub packing_box: Entity,
    pub kind: ItemKind,
}

/// The box belongs to another department and stays in the player's arms.
#[derive(Message, Debug, Clone, Copy)]
pub struct BoxRejected {
    pub packing_box: Entity,
    /// The [`BoxSpot`] the player tried.
    pub spot: Entity,
}

/// All boxes of the department are shelved.
#[derive(Message, Debug, Clone, Copy)]
pub struct DepartmentCompleted {
    pub department: Department,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct CoinsEarned {
    pub amount: u32,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct UpgradeBought {
    pub kind: UpgradeKind,
}

/// The player can't afford the upgrade.
#[derive(Message, Debug, Default, Clone, Copy)]
pub struct PurchaseRefused;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resources_start_at_their_agreed_values() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin, CorePlugin));
        app.update();

        let world = app.world();
        assert_eq!(*world.resource::<State<GameState>>().get(), GameState::Menu);
        assert_eq!(world.resource::<Basket>().capacity, 12);
        assert_eq!(world.resource::<PackingStation>().open_slots, 3);
        assert_eq!(world.resource::<WalkSpeed>().multiplier, 1.0);
        assert_eq!(world.resource::<Wallet>().coins, 0);
        for kind in UpgradeKind::ALL {
            assert_eq!(world.resource::<UpgradeLevels>().get(kind), 0);
        }
    }

    #[test]
    fn departments_are_indexed_in_order() {
        for (index, department) in Department::ALL.into_iter().enumerate() {
            assert_eq!(department.index(), index);
        }
    }

    #[test]
    fn overall_progress_adds_up_the_departments() {
        let mut progress = Progress::default();
        progress.department_mut(Department::Bakery).items_packed = 5;
        progress.department_mut(Department::Toys).items_packed = 7;
        progress.department_mut(Department::Toys).boxes_shelved = 1;

        let overall = progress.overall();
        assert_eq!(overall.items_packed, 12);
        assert_eq!(overall.boxes_shelved, 1);
        assert_eq!(progress.department(Department::Bakery).items_packed, 5);
    }
}
