//! What the player sees while playing: crosshair, held item, open boxes,
//! coins, overall progress and the Tab overview.

use bevy::{prelude::*, ui::UiSystems};

use super::{
    layer,
    style::{self, CREAM, GOLD, INK, PEACH, SAND, SOFT_INK},
};
use crate::core::*;

/// How long the coin counter's bounce takes, in seconds.
const BOUNCE_TIME: f32 = 0.35;
/// The coin counter closes most of its gap in this time, in seconds.
const COUNT_TIME: f32 = 0.25;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_hud).add_systems(
            // After all gameplay, so changes show in the same frame.
            PostUpdate,
            (
                show_and_hide,
                show_held,
                show_open_boxes,
                show_progress,
                show_coins,
            )
                .before(UiSystems::Prepare),
        );
    }
}

/// The parts of the display that come and go as a whole.
#[derive(Component, Clone, Copy)]
enum HudPart {
    /// Panels that stay in view behind the pause menu and the shop.
    Panels,
    Crosshair,
    Overview,
}

/// Text that follows the game.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum HudText {
    HeldName,
    HeldDepartment,
    HeldCount,
    BoxName(u8),
    BoxCount(u8),
    ItemsPacked,
    BoxesShelved,
    DepartmentItems(Department),
    DepartmentBoxes(Department),
    Coins,
}

#[derive(Component, Clone, Copy)]
enum HudSwatch {
    Held,
    Box(u8),
}

/// The filled part of a progress bar.
#[derive(Component, Clone, Copy)]
enum HudBar {
    Overall,
    Department(Department),
}

#[derive(Component)]
struct OpenBoxPanel;

/// The line for the box in the station slot with this index.
#[derive(Component)]
struct OpenBoxRow(u8);

#[derive(Component, Default)]
struct CoinCounter {
    /// The amount on display, on its way to the wallet's.
    shown: f32,
    /// Seconds left of the bounce.
    bounce: f32,
}

// ---------------------------------------------------------------------------
// Layout

fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Name::new("HUD"),
        HudPart::Panels,
        Visibility::Hidden,
        full_screen(),
        GlobalZIndex(layer::HUD),
        children![
            open_box_panel(),
            progress_panel(),
            coin_panel(),
            held_panel()
        ],
    ));
    commands.spawn((
        Name::new("Crosshair"),
        HudPart::Crosshair,
        Visibility::Hidden,
        centered(),
        GlobalZIndex(layer::HUD),
        children![(
            Node {
                width: px(8),
                height: px(8),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::WHITE.with_alpha(0.9)),
            BorderColor::all(INK.with_alpha(0.7)),
        )],
    ));
    commands.spawn((
        Name::new("Progress Overview"),
        HudPart::Overview,
        Visibility::Hidden,
        centered(),
        GlobalZIndex(layer::HUD + 1),
        children![overview_panel()],
    ));
}

fn full_screen() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

fn centered() -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..full_screen()
    }
}

fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}

fn open_box_panel() -> impl Bundle {
    (
        OpenBoxPanel,
        style::panel(Node {
            position_type: PositionType::Absolute,
            left: px(16),
            top: px(16),
            width: px(310),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..default()
        }),
        Children::spawn((
            Spawn(style::label("Open boxes", 18.0, SOFT_INK)),
            SpawnIter((0..MAX_OPEN_SLOTS).map(open_box_row)),
        )),
    )
}

fn open_box_row(index: u8) -> impl Bundle {
    (
        OpenBoxRow(index),
        row(8.0),
        children![
            (HudSwatch::Box(index), style::swatch(CREAM, 16.0)),
            (HudText::BoxName(index), style::label("", 17.0, INK)),
            // Pushes the count to the right.
            Node {
                flex_grow: 1.0,
                ..default()
            },
            (HudText::BoxCount(index), style::label("", 17.0, INK)),
        ],
    )
}

fn progress_panel() -> impl Bundle {
    (
        Node {
            width: percent(100),
            top: px(16),
            position_type: PositionType::Absolute,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            style::panel(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                width: px(390),
                ..default()
            }),
            children![
                style::bar(percent(100), 14.0, PEACH, HudBar::Overall),
                (
                    Node {
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    },
                    children![
                        (HudText::ItemsPacked, style::label("", 16.0, INK)),
                        (HudText::BoxesShelved, style::label("", 16.0, INK)),
                    ],
                ),
            ],
        )],
    )
}

fn coin_panel() -> impl Bundle {
    (
        CoinCounter::default(),
        style::panel(Node {
            position_type: PositionType::Absolute,
            right: px(16),
            top: px(16),
            ..row(10.0)
        }),
        children![
            style::swatch(GOLD, 26.0),
            (HudText::Coins, style::label("0", 26.0, INK)),
        ],
    )
}

fn held_panel() -> impl Bundle {
    (
        style::panel(Node {
            position_type: PositionType::Absolute,
            left: px(16),
            bottom: px(16),
            min_width: px(290),
            ..row(14.0)
        }),
        children![
            (HudSwatch::Held, style::swatch(CREAM, 34.0)),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                },
                children![
                    (HudText::HeldName, style::label("", 22.0, INK)),
                    (HudText::HeldDepartment, style::label("", 16.0, SOFT_INK)),
                    (HudText::HeldCount, style::label("", 16.0, INK)),
                ],
            ),
        ],
    )
}

fn overview_panel() -> impl Bundle {
    (
        style::panel(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            padding: UiRect::axes(px(26), px(20)),
            // Room for pop-up messages above it.
            margin: UiRect::top(px(140)),
            ..default()
        }),
        Children::spawn((
            Spawn((
                row(0.0),
                children![
                    overview_cell(390.0, style::label("Department", 17.0, SOFT_INK)),
                    overview_cell(110.0, style::label("Items", 17.0, SOFT_INK)),
                    overview_cell(70.0, style::label("Boxes", 17.0, SOFT_INK)),
                ],
            )),
            SpawnIter(Department::ALL.into_iter().map(overview_row)),
        )),
    )
}

fn overview_row(department: Department) -> impl Bundle {
    (
        row(0.0),
        children![
            overview_cell(34.0, style::swatch(department.color(), 20.0)),
            overview_cell(230.0, style::label(department.name(), 18.0, INK)),
            overview_cell(
                126.0,
                style::bar(
                    px(106),
                    12.0,
                    department.color().darker(0.08),
                    HudBar::Department(department),
                ),
            ),
            overview_cell(
                110.0,
                (
                    HudText::DepartmentItems(department),
                    style::label("", 18.0, INK),
                ),
            ),
            overview_cell(
                70.0,
                (
                    HudText::DepartmentBoxes(department),
                    style::label("", 18.0, INK),
                ),
            ),
        ],
    )
}

fn overview_cell(width: f32, content: impl Bundle) -> impl Bundle {
    (
        Node {
            width: px(width),
            ..default()
        },
        children![content],
    )
}

// ---------------------------------------------------------------------------
// Updates

fn show_and_hide(
    state: Res<State<GameState>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut parts: Query<(&HudPart, &mut Visibility)>,
) {
    let playing = *state.get() == GameState::Playing;
    for (part, mut visibility) in &mut parts {
        let visible = match part {
            HudPart::Panels => !matches!(state.get(), GameState::Menu | GameState::Won),
            HudPart::Crosshair => playing,
            HudPart::Overview => playing && keys.pressed(KeyCode::Tab),
        };
        visibility.set_if_neq(match visible {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        });
    }
}

/// The selected item, or the carried box while there is one.
fn show_held(
    basket: Res<Basket>,
    carried_box: Res<CarriedBox>,
    items: Query<&Item>,
    boxes: Query<&PackingBox>,
    mut texts: Query<(&HudText, &mut Text)>,
    mut swatches: Query<(&HudSwatch, &mut BackgroundColor)>,
) {
    let packing_box = carried_box.0.and_then(|entity| boxes.get(entity).ok());
    let selected = basket
        .items
        .get(basket.selected)
        .and_then(|&entity| items.get(entity).ok());

    let (name, department, count, color);
    if let Some(packing_box) = packing_box {
        name = packing_box.kind.map_or("Empty box", ItemKind::name);
        department = packing_box
            .department()
            .map(|department| format!("Shelve it in {}", department.name()));
        count = format!("Box of {}", packing_box.items.len());
        color = packing_box.department().map(Department::color);
    } else {
        name = selected.map_or("Nothing picked up", |item| item.kind.name());
        department = selected.map(|item| item.kind.department().name().into());
        count = format!("Basket {} / {}", basket.items.len(), basket.capacity);
        color = selected.map(|item| item.kind.department().color());
    }

    for (part, mut text) in &mut texts {
        match part {
            HudText::HeldName => set_text(&mut text, name),
            HudText::HeldDepartment => set_text(&mut text, department.as_deref().unwrap_or("-")),
            HudText::HeldCount => set_text(&mut text, &count),
            _ => {}
        }
    }
    for (part, mut background) in &mut swatches {
        if let HudSwatch::Held = part {
            background.set_if_neq(BackgroundColor(color.unwrap_or(SAND)));
        }
    }
}

fn show_open_boxes(
    slots: Query<&StationSlot>,
    boxes: Query<&PackingBox>,
    mut panel: Single<&mut Node, (With<OpenBoxPanel>, Without<OpenBoxRow>)>,
    mut rows: Query<(&OpenBoxRow, &mut Node)>,
    mut texts: Query<(&HudText, &mut Text)>,
    mut swatches: Query<(&HudSwatch, &mut BackgroundColor)>,
) {
    let mut in_slot = [None; MAX_OPEN_SLOTS as usize];
    for slot in &slots {
        if let Some(entry) = in_slot.get_mut(slot.index as usize) {
            *entry = slot.packing_box.and_then(|entity| boxes.get(entity).ok());
        }
    }
    let in_slot = |index: u8| in_slot[index as usize];

    show_node(
        &mut panel,
        (0..MAX_OPEN_SLOTS).any(|index| in_slot(index).is_some()),
    );
    for (row, mut node) in &mut rows {
        show_node(&mut node, in_slot(row.0).is_some());
    }
    for (part, mut text) in &mut texts {
        match *part {
            HudText::BoxName(index) => {
                if let Some(packing_box) = in_slot(index) {
                    let name = packing_box.kind.map_or("Empty box", ItemKind::name);
                    set_text(&mut text, name);
                }
            }
            HudText::BoxCount(index) => {
                if let Some(packing_box) = in_slot(index) {
                    let count = match packing_box.taped {
                        true => "Taped".into(),
                        false => format!("{}/{BOX_CAPACITY}", packing_box.items.len()),
                    };
                    set_text(&mut text, &count);
                }
            }
            _ => {}
        }
    }
    for (part, mut background) in &mut swatches {
        if let HudSwatch::Box(index) = *part {
            let department = in_slot(index).and_then(PackingBox::department);
            background.set_if_neq(BackgroundColor(department.map_or(SAND, Department::color)));
        }
    }
}

fn show_progress(
    progress: Res<Progress>,
    mut texts: Query<(&HudText, &mut Text)>,
    mut bars: Query<(&HudBar, &mut Node)>,
) {
    let overall = progress.overall();
    for (part, mut text) in &mut texts {
        let shown = match *part {
            HudText::ItemsPacked => format!("Packed {}", items_of(&overall)),
            HudText::BoxesShelved => format!("Shelved {}", boxes_of(&overall)),
            HudText::DepartmentItems(department) => items_of(progress.department(department)),
            HudText::DepartmentBoxes(department) => boxes_of(progress.department(department)),
            _ => continue,
        };
        set_text(&mut text, &shown);
    }
    for (part, mut node) in &mut bars {
        let tally = match *part {
            HudBar::Overall => &overall,
            HudBar::Department(department) => progress.department(department),
        };
        let width = percent(100.0 * fraction_done(tally));
        if node.width != width {
            node.width = width;
        }
    }
}

fn show_coins(
    time: Res<Time<Real>>,
    wallet: Res<Wallet>,
    mut earned: MessageReader<CoinsEarned>,
    counter: Single<(&mut CoinCounter, &mut UiTransform)>,
    mut texts: Query<(&HudText, &mut Text)>,
) {
    let (mut counter, mut transform) = counter.into_inner();
    let delta = time.delta_secs();

    if earned.read().count() > 0 {
        counter.bounce = BOUNCE_TIME;
    } else if counter.bounce > 0.0 {
        counter.bounce = (counter.bounce - delta).max(0.0);
    }
    let swell = (counter.bounce / BOUNCE_TIME * std::f32::consts::PI).sin();
    transform.set_if_neq(UiTransform::from_scale(Vec2::splat(1.0 + 0.18 * swell)));

    counter.shown = count_towards(counter.shown, wallet.coins as f32, delta);
    for (part, mut text) in &mut texts {
        if *part == HudText::Coins {
            set_text(&mut text, &counter.shown.round().to_string());
        }
    }
}

/// Moves quickly at first, and never slower than 20 coins a second.
fn count_towards(shown: f32, target: f32, delta: f32) -> f32 {
    let gap = target - shown;
    let step = (gap.abs() / COUNT_TIME).max(20.0) * delta;
    shown + gap.clamp(-step, step)
}

fn items_of(tally: &Tally) -> String {
    format!("{}/{}", tally.items_packed, tally.items_total)
}

fn boxes_of(tally: &Tally) -> String {
    format!("{}/{}", tally.boxes_shelved, tally.boxes_total)
}

/// Packing everything is half the work, and shelving it the other half.
fn fraction_done(tally: &Tally) -> f32 {
    let part = |done: usize, total: usize| done as f32 / total.max(1) as f32;
    (part(tally.items_packed, tally.items_total) + part(tally.boxes_shelved, tally.boxes_total))
        / 2.0
}

/// Leaves unchanged text alone, so it isn't laid out again.
fn set_text(text: &mut Mut<Text>, value: &str) {
    if text.0 != value {
        text.0 = value.into();
    }
}

fn show_node(node: &mut Mut<Node>, visible: bool) {
    let display = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::test_app::{enter, playing};

    fn text(app: &mut App, part: HudText) -> String {
        let mut texts = app.world_mut().query::<(&HudText, &Text)>();
        let (_, text) = texts
            .iter(app.world())
            .find(|(other, _)| **other == part)
            .expect("the part exists");
        text.0.clone()
    }

    fn visible(app: &mut App, wanted: fn(&HudPart) -> bool) -> bool {
        let mut parts = app.world_mut().query::<(&HudPart, &Visibility)>();
        let (_, visibility) = parts
            .iter(app.world())
            .find(|(part, _)| wanted(part))
            .expect("the part exists");
        *visibility != Visibility::Hidden
    }

    fn spawn_box(app: &mut App, kind: Option<u8>, items: usize, taped: bool) -> Entity {
        let packing_box = PackingBox {
            kind: kind.map(ItemKind),
            items: vec![Entity::PLACEHOLDER; items],
            taped,
        };
        app.world_mut().spawn(packing_box).id()
    }

    #[test]
    fn the_held_panel_follows_the_basket_and_the_carried_box() {
        let mut app = playing();
        assert_eq!(text(&mut app, HudText::HeldName), "Nothing picked up");
        assert_eq!(text(&mut app, HudText::HeldCount), "Basket 0 / 12");

        let items = [0, 12].map(|kind| {
            let kind = ItemKind(kind);
            app.world_mut().spawn(Item { kind }).id()
        });
        let mut basket = app.world_mut().resource_mut::<Basket>();
        basket.items = items.into();
        basket.selected = 1;
        basket.capacity = 16;
        app.update();
        assert_eq!(text(&mut app, HudText::HeldName), ItemKind(12).name());
        assert_eq!(text(&mut app, HudText::HeldDepartment), "Bakery");
        assert_eq!(text(&mut app, HudText::HeldCount), "Basket 2 / 16");

        let packing_box = spawn_box(&mut app, Some(0), 12, true);
        app.world_mut().resource_mut::<CarriedBox>().0 = Some(packing_box);
        app.update();
        assert_eq!(text(&mut app, HudText::HeldName), "Apple");
        assert_eq!(
            text(&mut app, HudText::HeldDepartment),
            "Shelve it in Produce"
        );
        assert_eq!(text(&mut app, HudText::HeldCount), "Box of 12");
    }

    #[test]
    fn the_open_box_list_shows_the_boxes_in_the_slots() {
        let mut app = playing();
        let boxes = [
            Some(spawn_box(&mut app, Some(0), 7, false)),
            Some(spawn_box(&mut app, None, 0, false)),
            None,
            Some(spawn_box(&mut app, Some(1), 12, true)),
        ];
        for (index, packing_box) in (0..).zip(boxes) {
            app.world_mut().spawn(StationSlot { index, packing_box });
        }
        app.update();

        let mut rows = app.world_mut().query::<(&OpenBoxRow, &Node)>();
        let mut shown: Vec<u8> = rows
            .iter(app.world())
            .filter(|(_, node)| node.display != Display::None)
            .map(|(row, _)| row.0)
            .collect();
        shown.sort();
        assert_eq!(shown, [0, 1, 3]);
        assert_eq!(text(&mut app, HudText::BoxName(0)), "Apple");
        assert_eq!(text(&mut app, HudText::BoxCount(0)), "7/12");
        assert_eq!(text(&mut app, HudText::BoxName(1)), "Empty box");
        assert_eq!(text(&mut app, HudText::BoxCount(1)), "0/12");
        assert_eq!(text(&mut app, HudText::BoxCount(3)), "Taped");
    }

    #[test]
    fn progress_shows_overall_and_per_department() {
        let mut app = playing();
        *app.world_mut()
            .resource_mut::<Progress>()
            .department_mut(Department::Toys) = Tally {
            items_packed: 72,
            items_total: 144,
            boxes_shelved: 3,
            boxes_total: 12,
        };
        app.update();

        assert_eq!(text(&mut app, HudText::ItemsPacked), "Packed 72/144");
        assert_eq!(text(&mut app, HudText::BoxesShelved), "Shelved 3/12");
        let toys = HudText::DepartmentBoxes(Department::Toys);
        assert_eq!(text(&mut app, toys), "3/12");
        let bakery = HudText::DepartmentItems(Department::Bakery);
        assert_eq!(text(&mut app, bakery), "0/0");
        let mut bars = app.world_mut().query::<(&HudBar, &Node)>();
        let (_, overall) = bars
            .iter(app.world())
            .find(|(bar, _)| matches!(bar, HudBar::Overall))
            .unwrap();
        assert_eq!(overall.width, percent(37.5));
    }

    #[test]
    fn earned_coins_tick_up_and_bounce() {
        let mut app = playing();
        app.world_mut().resource_mut::<Wallet>().coins = 60;
        app.world_mut().write_message(CoinsEarned { amount: 60 });
        app.update();
        let shown: f32 = text(&mut app, HudText::Coins).parse().unwrap();
        assert!((1.0..60.0).contains(&shown), "{shown}");

        app.update();
        let mut counters = app.world_mut().query::<(&CoinCounter, &UiTransform)>();
        let (_, transform) = counters.single(app.world()).unwrap();
        assert!(transform.scale.x > 1.0);

        for _ in 0..15 {
            app.update();
        }
        assert_eq!(text(&mut app, HudText::Coins), "60");
        let (_, transform) = counters.single(app.world()).unwrap();
        assert!((transform.scale.x - 1.0).abs() < 1e-3);
    }

    #[test]
    fn the_overview_shows_only_while_tab_is_held() {
        let mut app = playing();
        let is_overview = |part: &HudPart| matches!(part, HudPart::Overview);
        assert!(!visible(&mut app, is_overview));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Tab);
        app.update();
        assert!(visible(&mut app, is_overview));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Tab);
        app.update();
        assert!(!visible(&mut app, is_overview));
    }

    #[test]
    fn the_panels_hide_on_the_win_screen() {
        let mut app = playing();
        let is_panels = |part: &HudPart| matches!(part, HudPart::Panels);
        assert!(visible(&mut app, is_panels));
        enter(&mut app, GameState::Shopping);
        assert!(visible(&mut app, is_panels));
        enter(&mut app, GameState::Won);
        assert!(!visible(&mut app, is_panels));
    }
}
