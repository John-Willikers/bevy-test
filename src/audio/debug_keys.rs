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

use bevy::{ecs::system::SystemParam, prelude::*, time::common_conditions::on_real_timer};

use crate::core::*;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            send_once,
            send_repeatedly.run_if(on_real_timer(Duration::from_millis(40))),
        )
            // So the second sees the dummy that the first may have spawned.
            .chain(),
    );
}

/// Stands in for the box and the item in the messages, so that no real ones
/// change. There is one, which stays: readers may still have commands for it
/// waiting when the next key is pressed.
#[derive(Component)]
struct Dummy;

#[derive(SystemParam)]
struct DummyPlacer<'w, 's> {
    commands: Commands<'w, 's>,
    camera: Query<'w, 's, &'static GlobalTransform, With<PlayerCamera>>,
    dummies: Query<'w, 's, (Entity, &'static mut Transform), With<Dummy>>,
}

impl DummyPlacer<'_, '_> {
    /// Moves the dummy in front of the camera, and spawns it if needed.
    fn place(&mut self) -> Entity {
        let camera = self.camera.iter().next().copied().unwrap_or_default();
        let place = Transform::from_translation(camera.translation() + camera.forward() * 2.0);
        if let Some((dummy, mut transform)) = self.dummies.iter_mut().next() {
            *transform = place;
            return dummy;
        }
        self.commands
            .spawn((Name::new("Debug message dummy"), Dummy, place))
            .id()
    }
}

fn send_once(
    mut placer: DummyPlacer,
    keys: Res<ButtonInput<KeyCode>>,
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

    let dummy = placer.place();
    let mut commands = placer.commands;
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
    mut placer: DummyPlacer,
    keys: Res<ButtonInput<KeyCode>>,
    mut picked_up: MessageWriter<ItemPickedUp>,
    mut packed: MessageWriter<ItemPacked>,
    mut count: Local<usize>,
) {
    if !keys.any_pressed([KeyCode::Digit1, KeyCode::Digit2]) {
        return;
    }
    let item = placer.place();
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

#[cfg(test)]
mod tests {
    use bevy::{state::app::StatesPlugin, time::TimeUpdateStrategy};

    use super::*;

    /// Does to the entities what other areas may do: panics if one is gone.
    fn touch_entities(
        mut commands: Commands,
        mut picked_up: MessageReader<ItemPickedUp>,
        mut packed: MessageReader<ItemPacked>,
        mut taped: MessageReader<BoxTaped>,
        mut shelved: MessageReader<BoxShelved>,
        mut seen: Local<usize>,
    ) {
        let entities = (picked_up.read().map(|message| message.item))
            .chain(packed.read().map(|message| message.packing_box))
            .chain(taped.read().map(|message| message.packing_box))
            .chain(shelved.read().map(|message| message.packing_box));
        for entity in entities {
            *seen += 1;
            commands
                .entity(entity)
                .insert(Name::new(format!("Seen {}", *seen)));
        }
    }

    #[test]
    fn keys_share_one_dummy_that_stays_in_front_of_the_camera() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, TransformPlugin, CorePlugin))
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .add_plugins(plugin)
            // Reads each message a frame late, and flushes later still.
            .add_systems(First, touch_entities);
        let camera = app.world_mut().spawn((PlayerCamera, Transform::default()));
        let camera = camera.id();
        app.update();

        let mut dummies = Vec::new();
        for (step, key) in [
            KeyCode::Digit1,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit2,
            KeyCode::Digit5,
        ]
        .into_iter()
        .enumerate()
        {
            let x = step as f32;
            app.world_mut()
                .entity_mut(camera)
                .insert(GlobalTransform::from_xyz(x, 1.6, 0.0));
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
            let (dummy, transform) = app
                .world_mut()
                .query_filtered::<(Entity, &Transform), With<Dummy>>()
                .single(app.world())
                .unwrap();
            assert_eq!(transform.translation, Vec3::new(x, 1.6, -2.0));
            dummies.push(dummy);
        }
        app.update();
        assert!(dummies.iter().all(|dummy| *dummy == dummies[0]));
        let name = app.world().get::<Name>(dummies[0]).unwrap();
        assert_eq!(name.as_str(), "Seen 5");
    }
}
