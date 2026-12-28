//! Control hints. Each appears once, the first time it is needed.

use std::collections::VecDeque;

use bevy::{prelude::*, ui::UiSystems};

use super::{
    layer,
    style::{self, CREAM, Opacity},
};
use crate::core::*;

/// Seconds a hint stays if the player doesn't follow it.
const LIFETIME: f32 = 14.0;
/// Seconds a hint stays at least, so it can be read.
const MIN_TIME: f32 = 4.0;
const APPEAR_TIME: f32 = 0.3;
const FADE_TIME: f32 = 1.0;

pub struct HintsPlugin;

impl Plugin for HintsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hints>()
            .add_systems(Startup, spawn_bubble)
            .add_systems(
                PostUpdate,
                (watch_player, show_hint).chain().before(UiSystems::Prepare),
            );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hint {
    Collect,
    Pack,
    Tape,
    Shelve,
    Shop,
}

impl Hint {
    const COUNT: usize = 5;

    fn text(self) -> &'static str {
        match self {
            Self::Collect => {
                "WASD to walk, left click to pick items up.\n\
                 Hold it to keep collecting. Tab: progress"
            }
            Self::Pack => {
                "At the packing station, right click a box\n\
                 to pack an item. Hold it to keep packing"
            }
            Self::Tape => {
                "This box is full!\n\
                 Hold right click on it to tape it up"
            }
            Self::Shelve => {
                "Left click a taped box to lift it, then right\n\
                 click a shelf spot in its own department"
            }
            Self::Shop => {
                "You earned coins!\n\
                 Press E at the shop counter to spend them"
            }
        }
    }
}

/// Shows the hints one at a time.
#[derive(Resource, Default)]
struct Hints {
    /// Hints that were asked for or are no longer useful.
    used: [bool; Hint::COUNT],
    waiting: VecDeque<Hint>,
    current: Option<CurrentHint>,
}

struct CurrentHint {
    hint: Hint,
    age: f32,
    /// The age at which it is gone.
    end: f32,
}

impl Hints {
    fn need(&mut self, hint: Hint) {
        if !std::mem::replace(&mut self.used[hint as usize], true) {
            self.waiting.push_back(hint);
        }
    }

    /// The player knows how to do it now.
    fn learned(&mut self, hint: Hint) {
        self.used[hint as usize] = true;
        self.waiting.retain(|&waiting| waiting != hint);
        if let Some(current) = &mut self.current
            && current.hint == hint
        {
            current.end = current.end.min(current.age.max(MIN_TIME) + FADE_TIME);
        }
    }

    /// Moves on in time and returns what to show, and how solid.
    fn advance(&mut self, delta: f32) -> Option<(Hint, f32)> {
        if let Some(current) = &mut self.current {
            current.age += delta;
        }
        if self.current.as_ref().is_none_or(|c| c.age >= c.end) {
            self.current = self.waiting.pop_front().map(|hint| CurrentHint {
                hint,
                age: 0.0,
                end: LIFETIME,
            });
        }
        let current = self.current.as_ref()?;
        let opacity = (current.age / APPEAR_TIME)
            .min((current.end - current.age) / FADE_TIME)
            .clamp(0.0, 1.0);
        Some((current.hint, opacity))
    }
}

#[derive(Component)]
struct HintBubble;

fn spawn_bubble(mut commands: Commands) {
    commands.spawn((
        Name::new("Control Hint"),
        // Above the basket, which takes up the bottom 29% of the view.
        Node {
            position_type: PositionType::Absolute,
            right: px(16),
            bottom: percent(31),
            ..default()
        },
        GlobalZIndex(layer::HUD),
        Pickable::IGNORE,
        children![(HintBubble, style::bubble("", 17.0, CREAM))],
    ));
}

#[expect(clippy::too_many_arguments, reason = "one reader for each message")]
fn watch_player(
    state: Res<State<GameState>>,
    progress: Res<Progress>,
    mut hints: ResMut<Hints>,
    mut picked_up: MessageReader<ItemPickedUp>,
    mut packed: MessageReader<ItemPacked>,
    mut filled: MessageReader<BoxFilled>,
    mut taped: MessageReader<BoxTaped>,
    mut shelved: MessageReader<BoxShelved>,
    mut earned: MessageReader<CoinsEarned>,
) {
    match state.get() {
        // Someone who continues a tidy-up knows how to collect.
        GameState::Playing if progress.overall().items_packed == 0 => hints.need(Hint::Collect),
        GameState::Shopping => hints.learned(Hint::Shop),
        _ => {}
    }
    if picked_up.read().count() > 0 {
        hints.learned(Hint::Collect);
        hints.need(Hint::Pack);
    }
    if packed.read().count() > 0 {
        hints.learned(Hint::Pack);
    }
    if filled.read().count() > 0 {
        hints.need(Hint::Tape);
    }
    if taped.read().count() > 0 {
        hints.learned(Hint::Tape);
        hints.need(Hint::Shelve);
    }
    if shelved.read().count() > 0 {
        hints.learned(Hint::Shelve);
    }
    if earned.read().count() > 0 {
        hints.need(Hint::Shop);
    }
}

/// Hints wait while the player isn't playing.
fn show_hint(
    time: Res<Time<Real>>,
    state: Res<State<GameState>>,
    mut hints: ResMut<Hints>,
    bubble: Single<(&mut Text, &mut Opacity), With<HintBubble>>,
) {
    let (mut text, mut opacity) = bubble.into_inner();
    let shown = match state.get() {
        GameState::Playing => hints.advance(time.delta_secs()),
        _ => None,
    };
    if let Some((hint, _)) = shown
        && text.0 != hint.text()
    {
        text.0 = hint.text().into();
    }
    opacity.set_if_neq(Opacity(shown.map_or(0.0, |(_, opacity)| opacity)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::test_app::{enter, playing};

    #[test]
    fn hints_appear_once_and_one_at_a_time() {
        let mut hints = Hints::default();
        assert_eq!(hints.advance(1.0), None);
        hints.need(Hint::Collect);
        hints.need(Hint::Pack);
        hints.need(Hint::Collect);
        assert_eq!(hints.advance(1.0), Some((Hint::Collect, 0.0)));
        assert_eq!(hints.advance(1.0), Some((Hint::Collect, 1.0)));
        assert_eq!(hints.advance(LIFETIME), Some((Hint::Pack, 0.0)));
        assert_eq!(hints.advance(LIFETIME), None);
        hints.need(Hint::Collect);
        assert_eq!(hints.advance(1.0), None);
    }

    #[test]
    fn a_learned_hint_fades_early_but_can_be_read_first() {
        let mut hints = Hints::default();
        hints.need(Hint::Tape);
        hints.advance(0.0);
        hints.learned(Hint::Tape);
        assert_eq!(hints.advance(MIN_TIME), Some((Hint::Tape, 1.0)));
        assert_eq!(hints.advance(FADE_TIME), None);

        // Learned before it could be shown: never shown.
        hints.learned(Hint::Shop);
        hints.need(Hint::Shop);
        assert_eq!(hints.advance(0.1), None);
    }

    #[test]
    fn the_messages_bring_up_the_hints() {
        let mut app = playing();
        let mut bubbles = app
            .world_mut()
            .query_filtered::<(&Text, &Opacity), With<HintBubble>>();
        app.update();
        let (text, opacity) = bubbles.single(app.world()).unwrap();
        assert_eq!(text.0, Hint::Collect.text());
        assert!(opacity.0 > 0.0);

        app.world_mut().write_message(ItemPickedUp {
            item: Entity::PLACEHOLDER,
            kind: ItemKind(0),
        });
        for _ in 0..55 {
            app.update();
        }
        let (text, opacity) = bubbles.single(app.world()).unwrap();
        assert_eq!(text.0, Hint::Pack.text());
        assert!(opacity.0 > 0.0);

        enter(&mut app, GameState::Paused);
        let (_, opacity) = bubbles.single(app.world()).unwrap();
        assert_eq!(opacity.0, 0.0);
    }
}
