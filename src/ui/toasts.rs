//! Short pop-up messages below the progress bar.

use bevy::{prelude::*, ui::UiSystems};

use super::{
    layer,
    style::{self, GOLD, Opacity},
};
use crate::core::*;

/// Seconds a message stays, including the time it takes to appear and fade.
const LIFETIME: f32 = 4.0;
const APPEAR_TIME: f32 = 0.2;
const FADE_TIME: f32 = 0.6;
/// The oldest message makes room for a new one.
const MAX_SHOWN: usize = 3;

pub struct ToastsPlugin;

impl Plugin for ToastsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_list).add_systems(
            PostUpdate,
            (add_toasts, age_toasts, show_list)
                .chain()
                .before(UiSystems::Prepare),
        );
    }
}

#[derive(Component)]
struct ToastList;

#[derive(Component, Default)]
struct Toast {
    age: f32,
}

fn spawn_list(mut commands: Commands) {
    commands.spawn((
        Name::new("Pop-up Messages"),
        ToastList,
        Node {
            position_type: PositionType::Absolute,
            top: px(98),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(8),
            ..default()
        },
        GlobalZIndex(layer::TOASTS),
        Pickable::IGNORE,
    ));
}

fn add_toasts(
    mut commands: Commands,
    mut taped: MessageReader<BoxTaped>,
    mut bought: MessageReader<UpgradeBought>,
    mut completed: MessageReader<DepartmentCompleted>,
    list: Single<(Entity, Option<&Children>), With<ToastList>>,
) {
    let taped = taped.read().map(|message| {
        let color = message.kind.department().color();
        (taped_text(message.kind), 18.0, color)
    });
    let bought = bought
        .read()
        .map(|message| (upgrade_text(message.kind).to_string(), 18.0, GOLD));
    let completed = completed.read().map(|message| {
        let text = format!("{} is all tidied up!", message.department.name());
        (text, 25.0, message.department.color())
    });
    let new: Vec<_> = taped.chain(bought).chain(completed).collect();
    if new.is_empty() {
        return;
    }

    let (list, children) = list.into_inner();
    let mut shown: Vec<Entity> = children.map(|c| c.to_vec()).unwrap_or_default();
    for (text, size, color) in new {
        let toast = (
            Toast::default(),
            style::bubble(text, size, color),
            ChildOf(list),
        );
        shown.push(commands.spawn(toast).id());
    }
    for &oldest in shown.iter().rev().skip(MAX_SHOWN) {
        commands.entity(oldest).despawn();
    }
}

fn taped_text(kind: ItemKind) -> String {
    let department = kind.department().name();
    format!("Taped! {} goes to {department}", kind.name())
}

fn upgrade_text(kind: UpgradeKind) -> &'static str {
    match kind {
        UpgradeKind::Station => "Bigger station: one more open box!",
        UpgradeKind::Basket => "Bigger basket: carry more items!",
        UpgradeKind::Shoes => "Comfy shoes: walk faster!",
    }
}

fn age_toasts(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut toasts: Query<(Entity, &mut Toast, &mut Opacity)>,
) {
    for (entity, mut toast, mut opacity) in &mut toasts {
        toast.age += time.delta_secs();
        if toast.age >= LIFETIME {
            commands.entity(entity).despawn();
        }
        opacity.set_if_neq(Opacity(opacity_at(toast.age)));
    }
}

fn opacity_at(age: f32) -> f32 {
    (age / APPEAR_TIME)
        .min((LIFETIME - age) / FADE_TIME)
        .clamp(0.0, 1.0)
}

fn show_list(state: Res<State<GameState>>, mut list: Single<&mut Visibility, With<ToastList>>) {
    list.set_if_neq(match state.get() {
        GameState::Menu | GameState::Won => Visibility::Hidden,
        _ => Visibility::Inherited,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::test_app::playing;

    fn shown(app: &mut App) -> Vec<String> {
        let mut lists = app
            .world_mut()
            .query_filtered::<&Children, With<ToastList>>();
        let Ok(children) = lists.single(app.world()) else {
            return Vec::new();
        };
        children
            .iter()
            .map(|toast| app.world().get::<Text>(toast).unwrap().0.clone())
            .collect()
    }

    #[test]
    fn each_message_pops_up_and_goes_away() {
        let mut app = playing();
        app.world_mut().write_message(BoxTaped {
            packing_box: Entity::PLACEHOLDER,
            kind: ItemKind(0),
        });
        app.world_mut().write_message(UpgradeBought {
            kind: UpgradeKind::Shoes,
        });
        app.world_mut().write_message(DepartmentCompleted {
            department: Department::Toys,
        });
        app.update();
        assert_eq!(
            shown(&mut app),
            [
                "Taped! Apple goes to Produce",
                "Comfy shoes: walk faster!",
                "Toys is all tidied up!",
            ]
        );

        for _ in 0..45 {
            app.update();
        }
        assert!(shown(&mut app).is_empty());
    }

    #[test]
    fn the_oldest_makes_room() {
        let mut app = playing();
        for department in Department::ALL {
            app.world_mut()
                .write_message(DepartmentCompleted { department });
            app.update();
        }
        let shown = shown(&mut app);
        assert_eq!(shown.len(), MAX_SHOWN);
        assert_eq!(shown[2], "Stationery & Garden is all tidied up!");
    }

    /// Longer lines would cover the counts in the open box list.
    #[test]
    fn taped_messages_fit_beside_the_open_box_list() {
        for kind in ItemKind::all() {
            let text = taped_text(kind);
            assert!(text.len() <= 53, "{text}");
        }
    }

    #[test]
    fn toasts_fade_in_and_out() {
        assert_eq!(opacity_at(0.0), 0.0);
        assert_eq!(opacity_at(1.0), 1.0);
        assert!((0.1..0.9).contains(&opacity_at(LIFETIME - 0.3)));
        assert_eq!(opacity_at(LIFETIME), 0.0);
    }
}
