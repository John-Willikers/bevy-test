//! Number-row keys that send each message, to hear and see its response. Only
//! in debug builds.
//!
//! | Key | Sends | Key | Sends |
//! |---|---|---|---|
//! | 1 | `ItemPickedUp` | 7 | `CoinsEarned` |
//! | 2 | `ItemPacked`, a note higher each time | 8 | `UpgradeBought` |
//! | 3 | `ItemRejected` | 9 | `DepartmentCompleted`, the next each time |
//! | 4 | `BoxFilled` | 0 | `PurchaseRefused` |
//! | 5 | `BoxTaped` | - | `BoxRejected` |
//! | 6 | `BoxShelved` | = | nothing, but enters `GameState::Won` |
//!
//! Keys 1 and 2 repeat quickly while held, like hold-to-collect does.

use std::time::Duration;

use bevy::{prelude::*, time::common_conditions::on_real_timer};

use crate::core::*;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            send_once,
            send_repeatedly.run_if(on_real_timer(Duration::from_millis(40))),
        ),
    );
}

/// Stands in for the box and the item in the messages, so that no real ones
/// change. It is put in front of the camera.
#[derive(Component)]
struct Dummy;

fn send_once(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    camera: Query<&Transform, With<PlayerCamera>>,
    dummies: Query<Entity, With<Dummy>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut departments: Local<usize>,
) {
    const KEYS: [KeyCode; 10] = [
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
        KeyCode::Digit0,
        KeyCode::Minus,
        KeyCode::Equal,
    ];
    let Some(key) = KEYS.into_iter().find(|key| keys.just_pressed(*key)) else {
        return;
    };

    let camera = camera.iter().next().copied().unwrap_or_default();
    let place = Transform::from_translation(camera.translation + camera.forward() * 2.0);
    for dummy in &dummies {
        commands.entity(dummy).despawn();
    }
    let dummy = commands
        .spawn((Name::new("Debug message dummy"), Dummy, place))
        .id();
    let kind = ItemKind(0);
    match key {
        KeyCode::Digit3 => commands.write_message(ItemRejected {
            item: dummy,
            packing_box: dummy,
        }),
        KeyCode::Digit4 => commands.write_message(BoxFilled {
            packing_box: dummy,
            kind,
        }),
        KeyCode::Digit5 => commands.write_message(BoxTaped {
            packing_box: dummy,
            kind,
        }),
        KeyCode::Digit6 => commands.write_message(BoxShelved {
            packing_box: dummy,
            kind,
        }),
        KeyCode::Digit7 => commands.write_message(CoinsEarned { amount: 10 }),
        KeyCode::Digit8 => commands.write_message(UpgradeBought {
            kind: UpgradeKind::Shoes,
        }),
        KeyCode::Digit9 => {
            let department = Department::ALL[*departments % Department::COUNT];
            *departments += 1;
            commands.write_message(DepartmentCompleted { department })
        }
        KeyCode::Digit0 => commands.write_message(PurchaseRefused),
        KeyCode::Minus => commands.write_message(BoxRejected {
            packing_box: dummy,
            spot: dummy,
        }),
        _ => {
            next_state.set(GameState::Won);
            &mut commands
        }
    };
}

fn send_repeatedly(
    keys: Res<ButtonInput<KeyCode>>,
    mut picked_up: MessageWriter<ItemPickedUp>,
    mut packed: MessageWriter<ItemPacked>,
    mut count: Local<usize>,
) {
    let item = Entity::PLACEHOLDER;
    let kind = ItemKind(0);
    if keys.pressed(KeyCode::Digit1) {
        picked_up.write(ItemPickedUp { item, kind });
    }
    if keys.pressed(KeyCode::Digit2) {
        *count = *count % BOX_CAPACITY + 1;
        packed.write(ItemPacked {
            item,
            kind,
            packing_box: item,
            count: *count,
        });
    }
}
