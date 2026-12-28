//! What upgrades cost and do, and the rules for buying them.

use bevy::prelude::*;

use crate::core::*;

/// What a level of an upgrade gives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    OpenBoxes(u8),
    BasketCapacity(usize),
    /// How many times the normal walking speed.
    Speed(f32),
}

impl Effect {
    pub fn text(self) -> String {
        match self {
            Self::OpenBoxes(count) => format!("{count} open boxes"),
            Self::BasketCapacity(count) => format!("Carry {count} items"),
            Self::Speed(multiplier) => {
                let faster = ((multiplier - 1.0) * 100.0).round();
                if faster == 0.0 {
                    "Normal speed".into()
                } else {
                    format!("{faster}% faster")
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Level {
    pub price: u32,
    pub effect: Effect,
}

#[derive(Debug)]
pub struct Upgrade {
    pub kind: UpgradeKind,
    pub name: &'static str,
    /// The effect at level 0.
    pub start: Effect,
    /// Level 1 and up, bought in this order.
    pub levels: &'static [Level],
}

const fn level(price: u32, effect: Effect) -> Level {
    Level { price, effect }
}

/// In the order of [`UpgradeKind::ALL`].
pub const UPGRADES: [Upgrade; UpgradeKind::ALL.len()] = [
    Upgrade {
        kind: UpgradeKind::Station,
        name: "Bigger station",
        start: Effect::OpenBoxes(STARTING_OPEN_SLOTS),
        levels: &[
            level(20, Effect::OpenBoxes(4)),
            level(40, Effect::OpenBoxes(5)),
            level(70, Effect::OpenBoxes(6)),
            level(100, Effect::OpenBoxes(7)),
            level(130, Effect::OpenBoxes(MAX_OPEN_SLOTS)),
        ],
    },
    Upgrade {
        kind: UpgradeKind::Basket,
        name: "Bigger basket",
        start: Effect::BasketCapacity(STARTING_BASKET_CAPACITY),
        levels: &[
            level(30, Effect::BasketCapacity(16)),
            level(60, Effect::BasketCapacity(20)),
            level(90, Effect::BasketCapacity(24)),
        ],
    },
    Upgrade {
        kind: UpgradeKind::Shoes,
        name: "Comfy shoes",
        start: Effect::Speed(1.0),
        levels: &[
            level(20, Effect::Speed(1.15)),
            level(40, Effect::Speed(1.3)),
            level(60, Effect::Speed(1.45)),
        ],
    },
];

impl Upgrade {
    pub fn of(kind: UpgradeKind) -> &'static Self {
        &UPGRADES[kind as usize]
    }

    /// The effect once `level` levels are bought. A level above the highest,
    /// as a damaged save could have, counts as the highest.
    pub fn effect(&self, level: u8) -> Effect {
        match (level as usize).min(self.levels.len()) {
            0 => self.start,
            level => self.levels[level - 1].effect,
        }
    }

    /// What comes after `level`, or `None` when that is the highest.
    pub fn next(&self, level: u8) -> Option<Level> {
        self.levels.get(level as usize).copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    TooExpensive,
    MaxedOut,
}

/// Takes the coins and raises the level, or changes nothing.
pub fn buy(
    kind: UpgradeKind,
    wallet: &mut Wallet,
    levels: &mut UpgradeLevels,
) -> Result<(), Refusal> {
    let next = Upgrade::of(kind)
        .next(levels.get(kind))
        .ok_or(Refusal::MaxedOut)?;
    wallet.coins = wallet
        .coins
        .checked_sub(next.price)
        .ok_or(Refusal::TooExpensive)?;
    *levels.get_mut(kind) += 1;
    Ok(())
}

/// Makes the game follow [`UpgradeLevels`]. Run this system after changing
/// them, with `run_system_cached`: after buying and after loading a save.
pub fn apply_upgrades(
    levels: Res<UpgradeLevels>,
    mut station: ResMut<PackingStation>,
    mut basket: ResMut<Basket>,
    mut walk_speed: ResMut<WalkSpeed>,
) {
    for upgrade in &UPGRADES {
        match upgrade.effect(levels.get(upgrade.kind)) {
            Effect::OpenBoxes(count) => station.open_slots = count,
            Effect::BasketCapacity(count) => basket.capacity = count,
            Effect::Speed(multiplier) => walk_speed.multiplier = multiplier,
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    fn world(levels: UpgradeLevels) -> World {
        let mut world = World::new();
        world.insert_resource(levels);
        world.init_resource::<PackingStation>();
        world.init_resource::<Basket>();
        world.init_resource::<WalkSpeed>();
        world.run_system_once(apply_upgrades).unwrap();
        world
    }

    fn effects(world: &World) -> (u8, usize, f32) {
        (
            world.resource::<PackingStation>().open_slots,
            world.resource::<Basket>().capacity,
            world.resource::<WalkSpeed>().multiplier,
        )
    }

    #[test]
    fn the_table_is_in_order_and_costs_660_coins() {
        let mut total = 0;
        for (kind, upgrade) in UpgradeKind::ALL.into_iter().zip(&UPGRADES) {
            assert_eq!(upgrade.kind, kind);
            assert_eq!(Upgrade::of(kind).name, upgrade.name);
            total += upgrade.levels.iter().map(|level| level.price).sum::<u32>();
        }
        assert_eq!(total, 660);
    }

    #[test]
    fn each_level_is_bought_once_and_in_order() {
        for upgrade in &UPGRADES {
            let kind = upgrade.kind;
            let mut wallet = Wallet { coins: 1000 };
            let mut levels = UpgradeLevels::default();
            for (bought, level) in (1..).zip(upgrade.levels) {
                let before = wallet.coins;
                assert_eq!(buy(kind, &mut wallet, &mut levels), Ok(()));
                assert_eq!(before - wallet.coins, level.price);
                assert_eq!(levels.get(kind), bought);
            }
            let (coins, top) = (wallet.coins, levels);
            let refused = buy(kind, &mut wallet, &mut levels);
            assert_eq!(refused, Err(Refusal::MaxedOut));
            assert_eq!((wallet.coins, levels), (coins, top));
        }
    }

    #[test]
    fn a_price_must_be_paid_in_full() {
        let mut wallet = Wallet { coins: 19 };
        let mut levels = UpgradeLevels::default();
        for kind in UpgradeKind::ALL {
            let refused = buy(kind, &mut wallet, &mut levels);
            assert_eq!(refused, Err(Refusal::TooExpensive));
        }
        assert_eq!((wallet.coins, levels), (19, UpgradeLevels::default()));

        wallet.coins = 20;
        assert_eq!(buy(UpgradeKind::Shoes, &mut wallet, &mut levels), Ok(()));
        assert_eq!(wallet.coins, 0);
    }

    #[test]
    fn levels_decide_the_effects() {
        let levels = |station, basket, shoes| UpgradeLevels {
            station,
            basket,
            shoes,
        };
        assert_eq!(effects(&world(levels(0, 0, 0))), (3, 12, 1.0));
        assert_eq!(effects(&world(levels(1, 2, 3))), (4, 20, 1.45));
        assert_eq!(effects(&world(levels(5, 3, 1))), (8, 24, 1.15));
        assert_eq!(effects(&world(levels(99, 99, 99))), (8, 24, 1.45));
    }

    #[test]
    fn a_bigger_basket_keeps_its_items() {
        let mut world = world(UpgradeLevels::default());
        let items: Vec<Entity> = (0..12).map(|_| world.spawn_empty().id()).collect();
        let mut basket = world.resource_mut::<Basket>();
        basket.items = items.clone();
        basket.selected = 7;
        world.resource_mut::<UpgradeLevels>().basket = 1;
        world.run_system_once(apply_upgrades).unwrap();

        let basket = world.resource::<Basket>();
        assert_eq!((basket.capacity, basket.selected), (16, 7));
        assert_eq!(basket.items, items);
    }
}
