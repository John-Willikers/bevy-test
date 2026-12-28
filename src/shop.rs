//! Earning coins and buying upgrades at the shop counter.

mod screen;
mod upgrades;

use bevy::prelude::*;

use crate::core::*;
use upgrades::{Refusal, buy};

// For loading a save.
#[allow(unused_imports)]
pub use upgrades::{Effect, Upgrade, apply_upgrades};

pub const COINS_PER_BOX: u32 = 10;
pub const COINS_PER_DEPARTMENT: u32 = 50;

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        // In every state, because the last box also wins the game.
        app.add_plugins(screen::plugin)
            .add_systems(Last, pay_for_work.in_set(PayForWork))
            .add_observer(buy_upgrade);
        #[cfg(debug_assertions)]
        app.add_systems(Update, give_debug_coins);
    }
}

/// Pays for the boxes shelved in this frame, in `Last`. So at the end of a
/// frame, when the game is saved, the coins always match the shelves.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PayForWork;

fn pay_for_work(
    mut shelved: MessageReader<BoxShelved>,
    mut completed: MessageReader<DepartmentCompleted>,
    mut wallet: ResMut<Wallet>,
    mut earned: MessageWriter<CoinsEarned>,
) {
    let boxes = shelved.read().map(|_| COINS_PER_BOX);
    let departments = completed.read().map(|_| COINS_PER_DEPARTMENT);
    for amount in boxes.chain(departments) {
        wallet.coins = wallet.coins.saturating_add(amount);
        earned.write(CoinsEarned { amount });
    }
}

/// C gives coins, to try the upgrades. Only in debug builds.
#[cfg(debug_assertions)]
fn give_debug_coins(
    keys: Res<ButtonInput<KeyCode>>,
    mut wallet: ResMut<Wallet>,
    mut earned: MessageWriter<CoinsEarned>,
) {
    const AMOUNT: u32 = 100;
    if keys.just_pressed(KeyCode::KeyC) {
        wallet.coins = wallet.coins.saturating_add(AMOUNT);
        earned.write(CoinsEarned { amount: AMOUNT });
    }
}

/// The player asks for the next level of an upgrade.
#[derive(Event, Debug, Clone, Copy)]
struct BuyUpgrade(UpgradeKind);

fn buy_upgrade(
    order: On<BuyUpgrade>,
    mut commands: Commands,
    mut wallet: ResMut<Wallet>,
    mut levels: ResMut<UpgradeLevels>,
    mut bought: MessageWriter<UpgradeBought>,
    mut refused: MessageWriter<PurchaseRefused>,
    cards: Query<(Entity, &screen::Card)>,
) {
    let kind = order.0;
    match buy(kind, &mut wallet, &mut levels) {
        Ok(()) => {
            commands.run_system_cached(apply_upgrades);
            bought.write(UpgradeBought { kind });
        }
        Err(Refusal::TooExpensive) => {
            refused.write_default();
            for (entity, _) in cards.iter().filter(|(_, card)| card.0 == kind) {
                commands.entity(entity).insert(screen::Wobble::default());
            }
        }
        // The shop has nothing left to sell here.
        Err(Refusal::MaxedOut) => {}
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;

    use super::*;

    fn shop() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, CorePlugin, ShopPlugin))
            .init_resource::<ButtonInput<KeyCode>>();
        app
    }

    fn coins(app: &App) -> u32 {
        app.world().resource::<Wallet>().coins
    }

    fn shelve(app: &mut App, kind: ItemKind) {
        app.world_mut().write_message(BoxShelved {
            packing_box: Entity::PLACEHOLDER,
            kind,
        });
    }

    /// The amounts sent since the last call.
    fn amounts(app: &mut App) -> Vec<u32> {
        let mut messages = app.world_mut().resource_mut::<Messages<CoinsEarned>>();
        messages.drain().map(|message| message.amount).collect()
    }

    #[test]
    fn a_shelved_box_pays_once() {
        let mut app = shop();
        shelve(&mut app, ItemKind(0));
        app.update();
        assert_eq!(coins(&app), 10);
        assert_eq!(amounts(&mut app), [10]);
        app.update();
        app.update();
        assert_eq!(coins(&app), 10);
        assert!(amounts(&mut app).is_empty());
    }

    #[test]
    fn a_full_game_pays_1360_coins() {
        let mut app = shop();
        for kind in ItemKind::all() {
            shelve(&mut app, kind);
            if (kind.0 as usize + 1).is_multiple_of(KINDS_PER_DEPARTMENT) {
                let department = kind.department();
                app.world_mut()
                    .write_message(DepartmentCompleted { department });
            }
            app.update();
        }
        app.update();
        assert_eq!(coins(&app), 1360);
    }

    #[test]
    fn a_purchase_works_right_away_and_a_refused_one_changes_nothing() {
        let mut app = shop();
        app.world_mut().resource_mut::<Wallet>().coins = 50;
        app.world_mut().trigger(BuyUpgrade(UpgradeKind::Station));
        app.world_mut().flush();
        assert_eq!(coins(&app), 30);
        assert_eq!(app.world().resource::<PackingStation>().open_slots, 4);
        let bought = app.world().resource::<Messages<UpgradeBought>>();
        assert_eq!(bought.len(), 1);

        app.world_mut().trigger(BuyUpgrade(UpgradeKind::Station));
        app.world_mut().flush();
        assert_eq!(coins(&app), 30);
        assert_eq!(app.world().resource::<PackingStation>().open_slots, 4);
        assert_eq!(app.world().resource::<Messages<UpgradeBought>>().len(), 1);
        let refused = app.world().resource::<Messages<PurchaseRefused>>();
        assert_eq!(refused.len(), 1);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn the_debug_key_gives_coins() {
        let mut app = shop();
        crate::ui::test_app::tap(&mut app, KeyCode::KeyC);
        app.update();
        assert_eq!(coins(&app), 100);
        assert_eq!(amounts(&mut app), [100]);
    }
}
