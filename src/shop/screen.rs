//! The prompt at the shop counter and the screen that sells the upgrades.

use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    ui::{InteractionDisabled, UiSystems},
    ui_widgets::{Activate, observe},
};

use super::{
    BuyUpgrade,
    upgrades::{UPGRADES, Upgrade},
};
use crate::{
    core::*,
    ui::{
        layer,
        style::{self, CREAM, GOLD, INK, Opacity, SAND, SOFT_INK},
    },
};

/// How far from the middle of the counter the player can shop, in metres
/// along the floor.
const REACH: f32 = 2.5;
/// Seconds the prompt takes to appear or fade.
const PROMPT_FADE: f32 = 0.15;
const WOBBLE_TIME: f32 = 0.45;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_prompt)
        .add_systems(Update, open_and_close)
        .add_systems(OnEnter(GameState::Shopping), spawn_screen)
        .add_systems(
            PostUpdate,
            (show_prompt, show_offers, wobble).before(UiSystems::Prepare),
        );
}

// ---------------------------------------------------------------------------
// At the counter

#[derive(SystemParam)]
struct Counter<'w, 's> {
    camera: Query<'w, 's, &'static GlobalTransform, With<PlayerCamera>>,
    counters: Query<'w, 's, &'static GlobalTransform, With<ShopCounter>>,
}

impl Counter<'_, '_> {
    fn in_reach(&self) -> bool {
        self.camera.iter().any(|camera| {
            let player = camera.translation().xz();
            self.counters
                .iter()
                .any(|counter| counter.translation().xz().distance(player) <= REACH)
        })
    }
}

fn open_and_close(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    counter: Counter,
    mut next: ResMut<NextState<GameState>>,
) {
    let e = keys.just_pressed(KeyCode::KeyE);
    match state.get() {
        GameState::Playing if e && counter.in_reach() => next.set(GameState::Shopping),
        GameState::Shopping if e || keys.just_pressed(KeyCode::Escape) => {
            next.set(GameState::Playing);
        }
        _ => {}
    }
}

#[derive(Component)]
struct Prompt;

fn spawn_prompt(mut commands: Commands) {
    commands.spawn((
        Name::new("Shop Prompt"),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            // Above the basket and its selected item, at every capacity.
            bottom: percent(39),
            justify_content: JustifyContent::Center,
            ..default()
        },
        GlobalZIndex(layer::HUD),
        Pickable::IGNORE,
        children![(Prompt, style::bubble("Press E to shop", 20.0, GOLD))],
    ));
}

fn show_prompt(
    time: Res<Time<Real>>,
    state: Res<State<GameState>>,
    counter: Counter,
    mut opacity: Single<&mut Opacity, With<Prompt>>,
) {
    let step = time.delta_secs() / PROMPT_FADE;
    let shown = match state.get() {
        GameState::Playing if counter.in_reach() => (opacity.0 + step).min(1.0),
        GameState::Playing => (opacity.0 - step).max(0.0),
        // The other states have screens of their own.
        _ => 0.0,
    };
    opacity.set_if_neq(Opacity(shown));
}

// ---------------------------------------------------------------------------
// The screen

#[derive(Component, Clone, Copy)]
pub struct Card(pub UpgradeKind);

/// Dims the card of an upgrade that is too expensive.
#[derive(Component)]
struct Veil(UpgradeKind);

/// Lights up once this level is bought.
#[derive(Component)]
struct Pip {
    kind: UpgradeKind,
    level: u8,
}

#[derive(Component)]
struct BuyButton(UpgradeKind);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum ShopText {
    Coins,
    Level(UpgradeKind),
    Now(UpgradeKind),
    Next(UpgradeKind),
}

fn spawn_screen(mut commands: Commands) {
    commands.spawn((
        Name::new("Shop"),
        style::overlay(GameState::Shopping),
        children![(
            style::screen_panel(),
            UiTransform::from_xy(px(0), px(30)),
            children![
                style::label("Upgrades", 36.0, INK),
                // Pop-up messages can cover the title, but not the balance.
                (
                    row(16.0),
                    Children::spawn(SpawnIter(UPGRADES.iter().map(card))),
                ),
                (
                    row(10.0),
                    children![
                        style::swatch(GOLD, 26.0),
                        (ShopText::Coins, style::label("", 26.0, INK)),
                    ],
                ),
                (
                    Name::new("Close Shop"),
                    style::button("Back to work (E)"),
                    observe(|_: On<Activate>, mut next: ResMut<NextState<GameState>>| {
                        next.set(GameState::Playing);
                    }),
                ),
            ],
        )],
    ));
}

fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}

fn card(upgrade: &Upgrade) -> impl Bundle {
    let kind = upgrade.kind;
    let pips = (1..=upgrade.levels.len() as u8).map(move |level| {
        let pip = Pip { kind, level };
        (pip, style::swatch(SAND, 18.0))
    });
    (
        Card(kind),
        style::panel(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(10),
            width: px(330),
            ..default()
        }),
        children![
            style::label(upgrade.name, 24.0, INK),
            (row(6.0), Children::spawn(SpawnIter(pips))),
            (ShopText::Level(kind), style::label("", 16.0, SOFT_INK)),
            (ShopText::Now(kind), style::label("", 16.0, SOFT_INK)),
            (ShopText::Next(kind), style::label("", 19.0, INK)),
            (
                Name::new(format!("Buy {kind:?}")),
                BuyButton(kind),
                style::button(""),
                observe(move |_: On<Activate>, mut commands: Commands| {
                    commands.trigger(BuyUpgrade(kind));
                }),
            ),
            (
                Veil(kind),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    left: px(0),
                    top: px(0),
                    border_radius: BorderRadius::all(px(15)),
                    ..default()
                },
                BackgroundColor(CREAM.with_alpha(0.45)),
                Visibility::Hidden,
                // The button below it still works, to say no.
                Pickable::IGNORE,
            ),
        ],
    )
}

fn show_offers(
    mut commands: Commands,
    wallet: Res<Wallet>,
    levels: Res<UpgradeLevels>,
    mut texts: Query<(Option<&ShopText>, &mut Text)>,
    buttons: Query<(Entity, &BuyButton, &Children, Has<InteractionDisabled>)>,
    mut pips: Query<(&Pip, &mut BackgroundColor)>,
    mut veils: Query<(&Veil, &mut Visibility)>,
) {
    let next = |kind| Upgrade::of(kind).next(levels.get(kind));

    for (part, mut text) in &mut texts {
        let Some(part) = part else { continue };
        text.set_if_neq(Text(match *part {
            ShopText::Coins => format!("{} coins", wallet.coins),
            ShopText::Level(kind) => {
                let highest = Upgrade::of(kind).levels.len();
                format!("Level {} of {highest}", levels.get(kind))
            }
            ShopText::Now(kind) => {
                format!("Now: {}", Upgrade::of(kind).effect(levels.get(kind)).text())
            }
            ShopText::Next(kind) => next(kind).map_or("That's the best one!".into(), |next| {
                format!("Next: {}", next.effect.text())
            }),
        }));
    }
    for (entity, button, children, disabled) in &buttons {
        let next = next(button.0);
        let wanted = next.map_or("Maxed out".into(), |next| {
            format!("Buy for {} coins", next.price)
        });
        for &child in children {
            if let Ok((_, mut text)) = texts.get_mut(child) {
                text.set_if_neq(Text(wanted.clone()));
            }
        }
        if next.is_none() && !disabled {
            commands.entity(entity).insert(InteractionDisabled);
        }
    }
    for (pip, mut color) in &mut pips {
        let bought = levels.get(pip.kind) >= pip.level;
        color.set_if_neq(BackgroundColor(if bought { GOLD } else { SAND }));
    }
    for (veil, mut visibility) in &mut veils {
        let too_expensive = next(veil.0).is_some_and(|next| next.price > wallet.coins);
        visibility.set_if_neq(match too_expensive {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        });
    }
}

/// Shakes a card to say no.
#[derive(Component, Default)]
pub struct Wobble {
    age: f32,
}

fn wobble(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut cards: Query<(Entity, &mut Wobble, &mut UiTransform)>,
) {
    for (entity, mut wobble, mut transform) in &mut cards {
        wobble.age += time.delta_secs();
        let left = 1.0 - wobble.age / WOBBLE_TIME;
        if left <= 0.0 {
            commands.entity(entity).remove::<Wobble>();
        }
        let offset = 9.0 * left.max(0.0) * (wobble.age * 38.0).sin();
        *transform = UiTransform::from_xy(px(offset), px(0));
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::{
        shop::ShopPlugin,
        ui::test_app::{enter, playing, state, tap},
    };

    /// The player stands this far from the counter.
    fn at_distance(distance: f32) -> App {
        let mut app = playing();
        app.add_plugins(ShopPlugin);
        // `Startup` is over already.
        app.world_mut().run_system_once(spawn_prompt).unwrap();
        app.world_mut()
            .spawn((ShopCounter, GlobalTransform::from_xyz(-7.0, 0.0, 2.0)));
        app.world_mut().spawn((
            PlayerCamera,
            GlobalTransform::from_xyz(-7.0 + distance, 1.6, 2.0),
        ));
        app.update();
        app
    }

    fn shopping(coins: u32) -> App {
        let mut app = at_distance(1.0);
        app.world_mut().resource_mut::<Wallet>().coins = coins;
        enter(&mut app, GameState::Shopping);
        app
    }

    fn click_buy(app: &mut App, kind: UpgradeKind) {
        let mut buttons = app.world_mut().query::<(Entity, &BuyButton)>();
        let (entity, _) = buttons
            .iter(app.world())
            .find(|(_, button)| button.0 == kind)
            .expect("the button exists");
        app.world_mut().trigger(Activate { entity });
        app.update();
    }

    fn text(app: &mut App, part: ShopText) -> String {
        let mut texts = app.world_mut().query::<(&ShopText, &Text)>();
        let (_, text) = texts
            .iter(app.world())
            .find(|(other, _)| **other == part)
            .expect("the text exists");
        text.0.clone()
    }

    fn button_text(app: &mut App, kind: UpgradeKind) -> String {
        let mut buttons = app.world_mut().query::<(&BuyButton, &Children)>();
        let (_, children) = buttons
            .iter(app.world())
            .find(|(button, _)| button.0 == kind)
            .unwrap();
        app.world().get::<Text>(children[0]).unwrap().0.clone()
    }

    fn dimmed(app: &mut App) -> Vec<UpgradeKind> {
        let mut veils = app.world_mut().query::<(&Veil, &Visibility)>();
        veils
            .iter(app.world())
            .filter(|(_, visibility)| **visibility != Visibility::Hidden)
            .map(|(veil, _)| veil.0)
            .collect()
    }

    #[test]
    fn e_opens_the_shop_only_at_the_counter() {
        for (distance, shown, expected) in [
            (2.4, 1.0, GameState::Shopping),
            (2.6, 0.0, GameState::Playing),
        ] {
            let mut app = at_distance(distance);
            app.update();
            let mut prompts = app.world_mut().query_filtered::<&Opacity, With<Prompt>>();
            assert_eq!(prompts.single(app.world()).unwrap().0, shown);
            tap(&mut app, KeyCode::KeyE);
            app.update();
            assert_eq!(state(&app), expected);
        }
    }

    #[test]
    fn e_and_esc_close_the_shop_without_pausing() {
        for key in [KeyCode::KeyE, KeyCode::Escape] {
            let mut app = shopping(0);
            app.update();
            tap(&mut app, key);
            for _ in 0..3 {
                app.update();
                assert_eq!(state(&app), GameState::Playing);
            }
            let mut cards = app.world_mut().query::<&Card>();
            assert_eq!(cards.iter(app.world()).count(), 0);
        }
    }

    #[test]
    fn the_cards_follow_the_purchases() {
        let mut app = shopping(50);
        assert_eq!(text(&mut app, ShopText::Coins), "50 coins");
        assert_eq!(dimmed(&mut app), []);
        let basket = UpgradeKind::Basket;
        assert_eq!(text(&mut app, ShopText::Level(basket)), "Level 0 of 3");
        assert_eq!(text(&mut app, ShopText::Now(basket)), "Now: 12 items");
        assert_eq!(text(&mut app, ShopText::Next(basket)), "Next: 16 items");
        assert_eq!(button_text(&mut app, basket), "Buy for 30 coins");

        click_buy(&mut app, basket);
        assert_eq!(text(&mut app, ShopText::Coins), "20 coins");
        assert_eq!(text(&mut app, ShopText::Level(basket)), "Level 1 of 3");
        assert_eq!(button_text(&mut app, basket), "Buy for 60 coins");
        assert_eq!(dimmed(&mut app), [basket]);
        assert_eq!(app.world().resource::<Basket>().capacity, 16);
    }

    #[test]
    fn a_card_that_is_too_expensive_wobbles_and_comes_to_rest() {
        let mut app = shopping(10);
        click_buy(&mut app, UpgradeKind::Shoes);
        let mut wobbling = app
            .world_mut()
            .query_filtered::<(&Card, &UiTransform), With<Wobble>>();
        let (card, transform) = wobbling.single(app.world()).unwrap();
        assert_eq!(card.0, UpgradeKind::Shoes);
        assert_ne!(*transform, UiTransform::IDENTITY);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(wobbling.iter(app.world()).count(), 0);
        let mut cards = app.world_mut().query_filtered::<&UiTransform, With<Card>>();
        assert!(
            cards
                .iter(app.world())
                .all(|transform| *transform == UiTransform::IDENTITY)
        );
        assert_eq!(app.world().resource::<Wallet>().coins, 10);
    }

    #[test]
    fn everything_can_be_bought_with_660_coins() {
        let mut app = shopping(660);
        for upgrade in &UPGRADES {
            for _ in upgrade.levels {
                click_buy(&mut app, upgrade.kind);
            }
            assert_eq!(button_text(&mut app, upgrade.kind), "Maxed out");
        }
        assert_eq!(app.world().resource::<Wallet>().coins, 0);
        assert_eq!(dimmed(&mut app), []);
        let mut buttons = app
            .world_mut()
            .query_filtered::<&BuyButton, With<InteractionDisabled>>();
        assert_eq!(buttons.iter(app.world()).count(), 3);
        assert_eq!(app.world().resource::<PackingStation>().open_slots, 8);
        assert_eq!(app.world().resource::<Basket>().capacity, 24);
        assert_eq!(app.world().resource::<WalkSpeed>().multiplier, 1.45);
    }
}
