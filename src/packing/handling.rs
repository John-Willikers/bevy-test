//! What the mouse does with a box at the station: the right button packs and
//! tapes, and the left one takes items back.

use bevy::{ecs::system::SystemParam, prelude::*};

use super::{
    closing::Lid,
    motion::{Hop, Wobble, packed_place},
    rules,
};
use crate::{carry::BasketShake, core::*};

/// For packing and for taking back: seconds from the first item of a press to
/// the second, long enough for a click to be about one item, and between the
/// later ones.
const HOLD_DELAY: f32 = 0.28;
const HOLD_INTERVAL: f32 = 0.1;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            (take_items_back, use_right_button)
                .chain()
                .run_if(in_state(GameState::Playing)),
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

type BoxData = (Entity, &'static mut PackingBox, &'static GlobalTransform);

/// Moves items into boxes.
#[derive(SystemParam)]
pub struct Packer<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub basket: ResMut<'w, Basket>,
    pub boxes: Query<'w, 's, BoxData>,
    items: Query<'w, 's, (&'static Item, &'static GlobalTransform)>,
    packed: MessageWriter<'w, ItemPacked>,
    filled: MessageWriter<'w, BoxFilled>,
    rejected: MessageWriter<'w, ItemRejected>,
}

impl Packer<'_, '_> {
    pub fn get(&self, packing_box: Entity) -> Option<&PackingBox> {
        self.boxes.get(packing_box).ok().map(|(_, it, ..)| it)
    }

    pub fn has_other_box(&self, kind: ItemKind, this: Entity) -> bool {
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
    pub fn put(&mut self, packing_box: Entity, item: Entity, kind: ItemKind) {
        let Ok((_, mut contents, box_at)) = self.boxes.get_mut(packing_box) else {
            return;
        };
        let count = rules::pack(&mut contents, item, kind);
        let place = packed_place(kind, count - 1);
        let from = self
            .items
            .get(item)
            .map_or(place, |(_, item_at)| item_at.reparented_to(box_at));
        self.commands
            .entity(item)
            .remove::<Carried>()
            // First, so that the item isn't a body when it gets its parent.
            .insert(Packed { packing_box })
            .insert((ChildOf(packing_box), from, Hop::new(from, place)));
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
        Wobble::start(&mut self.commands.entity(packing_box));
    }
}

/// Also for a click that began and ended within this frame.
fn is_down(buttons: &ButtonInput<MouseButton>, button: MouseButton) -> bool {
    buttons.pressed(button) || buttons.just_pressed(button)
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
    /// Pulls tape across this full box.
    Taping(Entity),
}

fn use_right_button(
    time: Res<Time>,
    state: Res<State<GameState>>,
    carried_box: Res<CarriedBox>,
    buttons: Res<ButtonInput<MouseButton>>,
    look_target: Res<LookTarget>,
    mut packer: Packer,
    mut lids: Query<(&mut Lid, &ChildOf)>,
    mut taped: MessageWriter<BoxTaped>,
    mut press: Local<RightPress>,
) {
    // A press that was used on a menu, or to put down a box, does nothing.
    if state.is_changed() || carried_box.0.is_some() || !is_down(&buttons, MouseButton::Right) {
        *press = RightPress::Idle;
        return;
    }
    let target = match *look_target {
        LookTarget::Box(entity) => packer.get(entity).map(|it| (entity, it)),
        _ => None,
    };

    if buttons.just_pressed(MouseButton::Right) {
        *press = RightPress::Idle;
        let Some((entity, packing_box)) = target else {
            return;
        };
        if rules::can_tape(packing_box) {
            *press = RightPress::Taping(entity);
        } else if !packing_box.taped && packer.pack_from_basket(entity, true) {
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
        RightPress::Taping(packing_box) => {
            let packing_box = *packing_box;
            let Some(kind) = target
                .filter(|(entity, it)| *entity == packing_box && rules::can_tape(it))
                .and_then(|(_, it)| it.kind)
            else {
                return;
            };
            let is_done = lids
                .iter_mut()
                .find(|(_, parent)| parent.parent() == packing_box)
                .is_some_and(|(mut lid, _)| lid.pull_tape(time.delta_secs()));
            if is_done && let Ok((_, mut contents, ..)) = packer.boxes.get_mut(packing_box) {
                contents.taped = true;
                taped.write(BoxTaped { packing_box, kind });
                *press = RightPress::Idle;
            }
        }
    }
}

/// The left button takes items out of the untaped box it is pressed on. It
/// lifts taped ones, which `shelving.rs` does.
fn take_items_back(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<GameState>>,
    carried_box: Res<CarriedBox>,
    buttons: Res<ButtonInput<MouseButton>>,
    look_target: Res<LookTarget>,
    items: Query<&Item>,
    mut boxes: Query<&mut PackingBox>,
    mut basket: ResMut<Basket>,
    mut shake: ResMut<BasketShake>,
    mut picked_up: MessageWriter<ItemPickedUp>,
    // The box, and the seconds until the next item.
    mut press: Local<Option<(Entity, f32)>>,
) {
    if state.is_changed() || carried_box.0.is_some() || !is_down(&buttons, MouseButton::Left) {
        *press = None;
        return;
    }
    let target = match *look_target {
        LookTarget::Box(entity) => Some(entity),
        _ => None,
    };
    let first = buttons.just_pressed(MouseButton::Left);
    if first {
        *press = target.map(|entity| (entity, 0.0));
    }
    let Some((entity, wait)) = &mut *press else {
        return;
    };
    *wait -= time.delta_secs();
    if *wait > 0.0 || target != Some(*entity) {
        return;
    }
    let Ok(mut packing_box) = boxes.get_mut(*entity) else {
        return;
    };
    if packing_box.taped || packing_box.items.is_empty() {
        return;
    }
    if basket.is_full() {
        shake.start();
        *press = None;
        return;
    }
    let Some(item) = rules::take_back(&mut packing_box) else {
        return;
    };
    *wait = if first { HOLD_DELAY } else { HOLD_INTERVAL };
    if basket.add(item) {
        commands
            .entity(item)
            .remove::<(Packed, Hop)>()
            .insert(Carried);
        if let Ok(item_data) = items.get(item) {
            picked_up.write(ItemPickedUp {
                item,
                kind: item_data.kind,
            });
        }
    }
}

/// Counted afresh, so it is right however the boxes were changed.
fn count_packed_items(boxes: Query<&PackingBox>, mut progress: ResMut<Progress>) {
    let counts = rules::count_packed(boxes);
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
        assert_in_place(&app, boxes[0]);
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

        // What is inside follows the box, and goes nowhere by itself, however
        // the box is turned and moved.
        for turn in 1..60 {
            let mut place = app.world_mut().get_mut::<Transform>(boxes[0]).unwrap();
            place.rotate_y(0.02 * turn as f32);
            place.translation.y += 0.01;
            step(&mut app, 1);
        }
        step(&mut app, 5 * SECOND);
        assert_in_place(&app, boxes[0]);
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

    #[test]
    fn a_left_click_takes_an_item_back_at_its_normal_size() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        let items = fill_basket(&mut app, &[0, 0]);
        look_at_box(&mut app, boxes[0]);
        press(&mut app, MouseButton::Right);
        step(&mut app, SECOND);
        release(&mut app, MouseButton::Right);
        assert_eq!(packed_count(&app), 2);

        click(&mut app, MouseButton::Left);
        step(&mut app, SECOND);
        assert_eq!(basket(&app).items, items[1..]);
        assert_eq!(contents(&app, boxes[0]).items, items[..1]);
        assert_eq!(packed_count(&app), 1);
        let item = app.world().entity(items[1]);
        assert!(item.contains::<Carried>());
        assert!(!item.contains::<Packed>() && !item.contains::<ChildOf>());
        assert!(!is_found_by_physics(&mut app, items[1]));

        // Dropped, it is an ordinary loose item again.
        click(&mut app, KeyCode::KeyQ);
        step(&mut app, SECOND);
        let item = app.world().entity(items[1]);
        assert_eq!(item.get::<Transform>().unwrap().scale, Vec3::ONE);
        assert!(!item.contains::<RigidBodyDisabled>() && !item.contains::<ColliderDisabled>());
        assert!(is_found_by_physics(&mut app, items[1]));
    }

    #[test]
    fn holding_empties_the_box_which_loses_its_claim() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        fill_basket(&mut app, &[3; 12]);
        look_at_box(&mut app, boxes[0]);
        press(&mut app, MouseButton::Right);
        step(&mut app, 2 * SECOND);
        release(&mut app, MouseButton::Right);
        assert!(contents(&app, boxes[0]).is_full());
        press(&mut app, MouseButton::Left);
        step(&mut app, 2 * SECOND);
        release(&mut app, MouseButton::Left);
        assert!(contents(&app, boxes[0]).items.is_empty());
        assert_eq!(contents(&app, boxes[0]).kind, None);
        assert_eq!(basket(&app).items.len(), 12);
        assert_eq!(packed_count(&app), 0);

        // The kind may use another box now.
        look_at_box(&mut app, boxes[1]);
        click(&mut app, MouseButton::Right);
        assert_eq!(contents(&app, boxes[1]).kind, Some(ItemKind(3)));
    }

    #[test]
    fn a_full_basket_takes_nothing_back() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        fill_basket(&mut app, &[3; 2]);
        look_at_box(&mut app, boxes[0]);
        click(&mut app, MouseButton::Right);
        app.world_mut().resource_mut::<Basket>().capacity = 1;
        press(&mut app, MouseButton::Left);
        assert!(app.world().resource::<BasketShake>().is_shaking());
        step(&mut app, SECOND);
        assert_eq!(contents(&app, boxes[0]).items.len(), 1);
        assert_eq!(basket(&app).items.len(), 1);
    }

    #[test]
    fn a_taped_box_keeps_its_items() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        let items = fill_basket(&mut app, &[3]);
        look_at_box(&mut app, boxes[0]);
        click(&mut app, MouseButton::Right);
        let mut packing_box = app.world_mut().get_mut::<PackingBox>(boxes[0]).unwrap();
        packing_box.taped = true;
        click(&mut app, MouseButton::Left);
        assert_eq!(contents(&app, boxes[0]).items, items);
        assert!(basket(&app).items.is_empty());
    }

    #[test]
    fn a_click_within_one_frame_counts() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        let items = fill_basket(&mut app, &[0, 0]);
        look_at_box(&mut app, boxes[0]);
        let mut quick_click = |button| {
            let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            buttons.press(button);
            buttons.release(button);
            step(&mut app, SECOND);
            contents(&app, boxes[0]).items.clone()
        };
        assert_eq!(quick_click(MouseButton::Right), items[..1]);
        assert_eq!(quick_click(MouseButton::Left), []);
    }

    #[test]
    fn dropping_and_packing_in_the_same_frame_loses_no_item() {
        for count in [1, 2] {
            let mut app = packing_app();
            let boxes = station_boxes(&mut app);
            let items = fill_basket(&mut app, &vec![0; count]);
            look_at_box(&mut app, boxes[0]);
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyQ);
            click(&mut app, MouseButton::Right);
            step(&mut app, SECOND);

            assert!(basket(&app).items.is_empty());
            assert_in_place(&app, boxes[0]);
            let packed = &contents(&app, boxes[0]).items;
            assert!(packed.len() <= 1);
            assert_eq!(packed_count(&app), packed.len());
            let mut loose = 0;
            for item in items {
                let entity = app.world().entity(item);
                assert!(!entity.contains::<Carried>());
                assert_eq!(entity.contains::<Packed>(), packed.contains(&item));
                if !entity.contains::<Packed>() {
                    loose += 1;
                    assert!(entity.contains::<Collider>());
                    assert!(!entity.contains::<ColliderDisabled>());
                    assert_eq!(entity.get::<Transform>().unwrap().scale, Vec3::ONE);
                }
            }
            assert_eq!(packed.len() + loose, count);
        }
    }
}
