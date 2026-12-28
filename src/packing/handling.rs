//! What the mouse does with a box at the station: the right button packs.

use bevy::{ecs::system::SystemParam, prelude::*};

use super::{
    motion::{Hop, Wobble, packed_place},
    rules,
};
use crate::core::*;

/// Seconds from the first item of a press to the second, long enough for a
/// click to be about one item, and between the later ones.
const HOLD_DELAY: f32 = 0.28;
const HOLD_INTERVAL: f32 = 0.1;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            use_right_button.run_if(in_state(GameState::Playing)),
            count_packed_items,
        )
            .chain()
            .in_set(HandleBoxes)
            .after(UpdateLookTarget),
    );
}

/// The systems that change what is in the boxes.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct HandleBoxes;

type BoxData = (
    Entity,
    &'static mut PackingBox,
    &'static GlobalTransform,
    Option<&'static mut Wobble>,
);

/// Moves items into boxes.
#[derive(SystemParam)]
struct Packer<'w, 's> {
    commands: Commands<'w, 's>,
    basket: ResMut<'w, Basket>,
    boxes: Query<'w, 's, BoxData>,
    items: Query<'w, 's, (&'static Item, &'static GlobalTransform)>,
    packed: MessageWriter<'w, ItemPacked>,
    filled: MessageWriter<'w, BoxFilled>,
    rejected: MessageWriter<'w, ItemRejected>,
}

impl Packer<'_, '_> {
    fn get(&self, packing_box: Entity) -> Option<&PackingBox> {
        self.boxes.get(packing_box).ok().map(|(_, it, ..)| it)
    }

    fn has_other_box(&self, kind: ItemKind, this: Entity) -> bool {
        self.boxes
            .iter()
            .any(|(entity, other, ..)| entity != this && other.kind == Some(kind))
    }

    /// Packs the item from the basket that suits the box best, and tells
    /// whether there was one.
    fn pack_from_basket(&mut self, packing_box: Entity, wobble_if_refused: bool) -> bool {
        let Some(claim) = self.get(packing_box).map(|it| it.kind) else {
            return false;
        };
        let basket: Vec<(Entity, ItemKind)> = self
            .basket
            .items
            .iter()
            .filter_map(|&item| Some((item, self.items.get(item).ok()?.0.kind)))
            .collect();
        let selected = self.basket.selected_item();
        let Some((item, kind)) = rules::choose_item(claim, &basket, selected) else {
            return false;
        };
        let accepted = self.accepts(packing_box, kind);
        if accepted && self.basket.remove(item) {
            self.put(packing_box, item, kind);
            return true;
        }
        if !accepted && wobble_if_refused {
            self.refuse(packing_box, item);
        }
        false
    }

    fn accepts(&self, packing_box: Entity, kind: ItemKind) -> bool {
        self.get(packing_box).is_some_and(|it| {
            rules::accepts(it, kind, self.has_other_box(kind, packing_box)).is_ok()
        })
    }

    /// Lets an accepted item hop into the box from wherever it is.
    fn put(&mut self, packing_box: Entity, item: Entity, kind: ItemKind) {
        let Ok((_, mut contents, box_at, _)) = self.boxes.get_mut(packing_box) else {
            return;
        };
        let count = rules::pack(&mut contents, item, kind);
        let place = packed_place(kind, count - 1);
        let from = self
            .items
            .get(item)
            .map_or(place, |(_, item_at)| item_at.reparented_to(box_at));
        self.commands.entity(item).remove::<Carried>().insert((
            Packed { packing_box },
            ChildOf(packing_box),
            from,
            Hop::new(from, place),
        ));
        self.packed.write(ItemPacked {
            item,
            kind,
            packing_box,
            count,
        });
        if contents.is_full() {
            self.filled.write(BoxFilled { packing_box, kind });
        }
    }

    fn refuse(&mut self, packing_box: Entity, item: Entity) {
        self.rejected.write(ItemRejected { item, packing_box });
        if let Ok((.., Some(mut wobble))) = self.boxes.get_mut(packing_box) {
            wobble.restart();
        } else {
            self.commands.entity(packing_box).insert(Wobble::default());
        }
    }
}

/// How the current press of the right button is going. What it does is
/// decided by the box it starts on.
#[derive(Default)]
enum RightPress {
    /// It does nothing, or nothing more.
    #[default]
    Idle,
    /// Goes on with every claimed box the player looks at.
    Packing {
        /// Seconds until the next item.
        wait: f32,
    },
}

fn use_right_button(
    time: Res<Time>,
    state: Res<State<GameState>>,
    carried_box: Res<CarriedBox>,
    buttons: Res<ButtonInput<MouseButton>>,
    look_target: Res<LookTarget>,
    mut packer: Packer,
    mut press: Local<RightPress>,
) {
    // A press that was used on a menu, or to put down a box, does nothing.
    if state.is_changed() || carried_box.0.is_some() || !buttons.pressed(MouseButton::Right) {
        *press = RightPress::Idle;
        return;
    }
    let target = match *look_target {
        LookTarget::Box(entity) => packer.get(entity).map(|it| (entity, it)),
        _ => None,
    };

    if buttons.just_pressed(MouseButton::Right) {
        *press = RightPress::Idle;
        if let Some((entity, packing_box)) = target
            && !packing_box.taped
            && !packing_box.is_full()
            && packer.pack_from_basket(entity, true)
        {
            *press = RightPress::Packing { wait: HOLD_DELAY };
        }
        return;
    }

    match &mut *press {
        RightPress::Idle => {}
        RightPress::Packing { wait } => {
            *wait -= time.delta_secs();
            // Only a new press claims an empty box.
            if *wait <= 0.0
                && let Some((entity, packing_box)) = target
                && packing_box.kind.is_some()
                && packer.pack_from_basket(entity, false)
            {
                *wait = HOLD_INTERVAL;
            }
        }
    }
}

/// Counted afresh, so it is right however the boxes were changed.
fn count_packed_items(boxes: Query<&PackingBox>, mut progress: ResMut<Progress>) {
    let counts = rules::count_packed(&boxes);
    for department in Department::ALL {
        let count = counts[department.index()];
        if progress.department(department).items_packed != count {
            progress.department_mut(department).items_packed = count;
        }
    }
}

#[cfg(test)]
mod tests {
    use avian3d::prelude::*;

    use super::*;
    use crate::packing::test_support::*;

    #[test]
    fn a_click_packs_one_item_and_claims_the_box() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        let items = fill_basket(&mut app, &[0, 0, 5]);
        look_at_box(&mut app, boxes[0]);
        let mut packed = app.world().resource::<Messages<ItemPacked>>().get_cursor();
        click(&mut app, MouseButton::Right);

        let message = *packed
            .read(app.world().resource::<Messages<ItemPacked>>())
            .next()
            .unwrap();
        assert_eq!((message.item, message.count), (items[0], 1));
        assert_eq!(basket(&app).items, items[1..]);
        assert_eq!(contents(&app, boxes[0]).items, items[..1]);
        assert_eq!(contents(&app, boxes[0]).kind, Some(ItemKind(0)));
        assert_eq!(packed_count(&app), 1);

        // It comes to stand in its compartment, and stays there.
        step(&mut app, 2 * SECOND);
        let item = app.world().entity(items[0]);
        assert_eq!(item.get::<Packed>().unwrap().packing_box, boxes[0]);
        assert_eq!(item.get::<ChildOf>().unwrap().parent(), boxes[0]);
        assert!(item.contains::<RigidBodyDisabled>() && item.contains::<ColliderDisabled>());
        assert!(!item.contains::<Carried>());
        let (place, goal) = (
            item.get::<Transform>().unwrap(),
            packed_place(ItemKind(0), 0),
        );
        assert!(place.translation.distance(goal.translation) < 1e-3);
        assert!((place.scale - goal.scale).length() < 1e-4);
    }

    #[test]
    fn holding_packs_everything_that_matches_and_nothing_else() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        let items = fill_basket(&mut app, &[0, 5, 0, 6, 0]);
        look_at_box(&mut app, boxes[0]);
        press(&mut app, MouseButton::Right);
        step(&mut app, 2 * SECOND);
        assert_eq!(
            contents(&app, boxes[0]).items,
            [items[0], items[2], items[4]]
        );
        assert_eq!(basket(&app).items, [items[1], items[3]]);
        // An empty box in view isn't claimed by accident.
        look_at_box(&mut app, boxes[1]);
        step(&mut app, SECOND);
        assert_eq!(contents(&app, boxes[1]).kind, None);
        assert_eq!(rejections(&app), 0);
    }

    #[test]
    fn wrong_items_stay_in_the_basket_and_the_box_wobbles_back() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        let items = fill_basket(&mut app, &[0, 5]);
        look_at_box(&mut app, boxes[0]);
        click(&mut app, MouseButton::Right);
        let before = *app.world().get::<Transform>(boxes[0]).unwrap();
        click(&mut app, MouseButton::Right);
        assert_eq!(rejections(&app), 1);
        assert_eq!(basket(&app).items, items[1..]);
        assert_eq!(contents(&app, boxes[0]).items.len(), 1);
        step(&mut app, 5);
        let wobbling = *app.world().get::<Transform>(boxes[0]).unwrap();
        assert!(wobbling.rotation.angle_between(before.rotation) > 0.01);
        step(&mut app, SECOND);
        let after = *app.world().get::<Transform>(boxes[0]).unwrap();
        assert!(after.rotation.angle_between(before.rotation) < 1e-3);
        assert!(after.translation.distance(before.translation) < 1e-4);
    }

    #[test]
    fn a_kind_with_a_box_is_refused_by_an_empty_one() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        fill_basket(&mut app, &[0, 0]);
        look_at_box(&mut app, boxes[0]);
        click(&mut app, MouseButton::Right);
        look_at_box(&mut app, boxes[1]);
        click(&mut app, MouseButton::Right);
        assert_eq!(rejections(&app), 1);
        assert_eq!(contents(&app, boxes[1]).kind, None);
        assert_eq!(basket(&app).items.len(), 1);
    }

    #[test]
    fn a_press_that_began_elsewhere_packs_nothing() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        fill_basket(&mut app, &[0, 0]);
        look_at_box(&mut app, boxes[0]);
        // In a menu.
        enter(&mut app, GameState::Paused);
        step(&mut app, 2);
        press(&mut app, MouseButton::Right);
        enter(&mut app, GameState::Playing);
        step(&mut app, SECOND);
        assert!(contents(&app, boxes[0]).items.is_empty());
        release(&mut app, MouseButton::Right);
        // With a box in the player's arms.
        let carried = app.world_mut().spawn(PackingBox::default()).id();
        app.world_mut().resource_mut::<CarriedBox>().0 = Some(carried);
        press(&mut app, MouseButton::Right);
        app.world_mut().resource_mut::<CarriedBox>().0 = None;
        step(&mut app, SECOND);
        assert!(contents(&app, boxes[0]).items.is_empty());
        assert_eq!(basket(&app).items.len(), 2);
    }

    #[test]
    fn the_twelfth_item_fills_the_box() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        fill_basket(&mut app, &[7; 12]);
        look_at_box(&mut app, boxes[0]);
        press(&mut app, MouseButton::Right);
        let mut filled = app.world().resource::<Messages<BoxFilled>>().get_cursor();
        let mut messages = 0;
        for _ in 0..3 * SECOND {
            step(&mut app, 1);
            messages += filled
                .read(app.world().resource::<Messages<BoxFilled>>())
                .count();
        }
        assert_eq!(messages, 1);
        assert!(contents(&app, boxes[0]).is_full());
        assert!(!contents(&app, boxes[0]).taped);
        assert_eq!(packed_count(&app), 12);
    }
}
