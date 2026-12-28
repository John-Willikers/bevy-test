//! Earning coins and buying upgrades at the shop counter.

use bevy::prelude::*;

use crate::core::*;

pub const COINS_PER_BOX: u32 = 10;
pub const COINS_PER_DEPARTMENT: u32 = 50;

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        // In every state, because the last box also wins the game.
        app.add_systems(Update, pay_for_work);
    }
}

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

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;

    use super::*;

    fn shop() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, CorePlugin, ShopPlugin));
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
}
