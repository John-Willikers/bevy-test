//! The short sounds that answer the player's actions. They are all tuned to
//! C major, like the music, so they go together however they overlap.

use std::{f32::consts::TAU, time::Duration};

use bevy::{audio::Volume, prelude::*};

use super::synth::{BandPass, Canvas, Clip, Noise, envelope, note};
use crate::core::*;

const RATE: u32 = 48_000;

/// Semitones from C5 for the 1st to the 12th item in a box: a pentatonic
/// climb, in which any two notes sound fine together, ending on a high C.
const PACKING_SCALE: [f32; BOX_CAPACITY] = [
    -5.0, -3.0, 0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0, 19.0, 24.0,
];

/// Pitches of the pickup pop, in semitones.
const POP_PITCHES: [f32; 5] = [0.0, 1.5, -1.0, 2.5, 0.7];

/// The coins wait for the thunk of the box they are paid for.
const COINS_DELAY: f32 = 0.22;
/// The jingle for a department waits for the thunk and the coins.
const JINGLE_DELAY: f32 = 0.55;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sfx {
    Pop,
    Plink,
    Boop,
    Chime,
    Tape,
    Thunk,
    Coins,
    Purchase,
    Jingle,
}

impl Sfx {
    const ALL: [Self; 9] = [
        Self::Pop,
        Self::Plink,
        Self::Boop,
        Self::Chime,
        Self::Tape,
        Self::Thunk,
        Self::Coins,
        Self::Purchase,
        Self::Jingle,
    ];

    /// The shortest time between two starts of this sound, in milliseconds.
    /// Requests in between are dropped: many items at once are one pop.
    fn gap(self) -> u64 {
        match self {
            Self::Pop | Self::Plink => 60,
            Self::Chime | Self::Thunk => 120,
            Self::Boop | Self::Coins => 250,
            Self::Tape => 400,
            Self::Purchase => 600,
            Self::Jingle => 1_500,
        }
    }

    fn clips(self) -> Vec<Clip> {
        match self {
            Self::Pop => POP_PITCHES.into_iter().map(pop).collect(),
            Self::Plink => PACKING_SCALE.into_iter().map(plink).collect(),
            Self::Boop => vec![boop()],
            Self::Chime => vec![chime()],
            Self::Tape => vec![tape()],
            Self::Thunk => vec![thunk()],
            Self::Coins => vec![coins()],
            Self::Purchase => vec![purchase()],
            Self::Jingle => vec![jingle()],
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<SfxBank>()
        .add_systems(Update, (remove_finished_sounds, play_sounds).chain());
}

/// The variants of each sound, indexed by [`Sfx`], with their lengths.
#[derive(Resource)]
struct SfxBank(Vec<Vec<(Handle<Clip>, Duration)>>);

impl FromWorld for SfxBank {
    fn from_world(world: &mut World) -> Self {
        let mut assets = world.resource_mut::<Assets<Clip>>();
        Self(
            Sfx::ALL
                .into_iter()
                .map(|sfx| {
                    sfx.clips()
                        .into_iter()
                        .map(|clip| {
                            let duration = clip.duration();
                            (assets.add(clip), duration)
                        })
                        .collect()
                })
                .collect(),
        )
    }
}

/// A sound effect that is playing.
#[derive(Component)]
struct PlayingSfx {
    sfx: Sfx,
    age: Duration,
    life: Duration,
}

/// How loud to start a sound, given the ages of the ones of its kind that are
/// still playing, or `None` to leave it out. In a quick series each sound is
/// softer than on its own, so that together they don't get much louder.
fn volume_among(sfx: Sfx, ages: impl Iterator<Item = Duration>) -> Option<f32> {
    /// Older sounds have mostly faded away.
    const RECENT: Duration = Duration::from_millis(350);

    let mut recent = 0;
    for age in ages {
        if age < Duration::from_millis(sfx.gap()) {
            return None;
        }
        if age < RECENT {
            recent += 1;
        }
    }
    Some(1.0 / (1.0 + 0.3 * recent as f32))
}

/// All messages that make a sound.
#[derive(bevy::ecs::system::SystemParam)]
struct SoundMessages<'w, 's> {
    picked_up: MessageReader<'w, 's, ItemPickedUp>,
    packed: MessageReader<'w, 's, ItemPacked>,
    item_rejected: MessageReader<'w, 's, ItemRejected>,
    box_rejected: MessageReader<'w, 's, BoxRejected>,
    purchase_refused: MessageReader<'w, 's, PurchaseRefused>,
    filled: MessageReader<'w, 's, BoxFilled>,
    taped: MessageReader<'w, 's, BoxTaped>,
    shelved: MessageReader<'w, 's, BoxShelved>,
    coins: MessageReader<'w, 's, CoinsEarned>,
    upgraded: MessageReader<'w, 's, UpgradeBought>,
    completed: MessageReader<'w, 's, DepartmentCompleted>,
}

impl SoundMessages<'_, '_> {
    /// The sounds to start now, each at most once, with the variant to use.
    /// Reads every message, so none is left to sound late.
    fn sounds(&mut self, pops: &mut usize) -> Vec<(Sfx, usize)> {
        let mut sounds = Vec::new();
        if self.picked_up.read().count() > 0 {
            *pops += 1;
            sounds.push((Sfx::Pop, *pops));
        }
        if let Some(packed) = self.packed.read().last() {
            sounds.push((Sfx::Plink, packed.count.clamp(1, BOX_CAPACITY) - 1));
        }
        let refusals = self.item_rejected.read().count()
            + self.box_rejected.read().count()
            + self.purchase_refused.read().count();
        for (count, sfx) in [
            (refusals, Sfx::Boop),
            (self.filled.read().count(), Sfx::Chime),
            (self.taped.read().count(), Sfx::Tape),
            (self.shelved.read().count(), Sfx::Thunk),
            (self.coins.read().count(), Sfx::Coins),
            (self.upgraded.read().count(), Sfx::Purchase),
            (self.completed.read().count(), Sfx::Jingle),
        ] {
            if count > 0 {
                sounds.push((sfx, 0));
            }
        }
        sounds
    }
}

fn play_sounds(
    mut commands: Commands,
    mut messages: SoundMessages,
    mut pops: Local<usize>,
    bank: Res<SfxBank>,
    playing: Query<&PlayingSfx>,
) {
    for (sfx, variant) in messages.sounds(&mut pops) {
        let same = playing.iter().filter(|playing| playing.sfx == sfx);
        let Some(volume) = volume_among(sfx, same.map(|playing| playing.age)) else {
            continue;
        };
        let variants = &bank.0[sfx as usize];
        let (clip, duration) = &variants[variant % variants.len()];
        commands.spawn((
            Name::new(format!("{sfx:?} sound")),
            AudioPlayer(clip.clone()),
            PlaybackSettings::ONCE.with_volume(Volume::Linear(volume)),
            PlayingSfx {
                sfx,
                age: Duration::ZERO,
                // Some extra for the time it takes to start.
                life: *duration + Duration::from_millis(300),
            },
        ));
    }
}

/// Goes by time rather than by the audio sink, because there is no sink on a
/// computer without a sound device.
fn remove_finished_sounds(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut playing: Query<(Entity, &mut PlayingSfx)>,
) {
    for (entity, mut sfx) in &mut playing {
        sfx.age += time.delta();
        if sfx.age >= sfx.life {
            commands.entity(entity).despawn();
        }
    }
}

// ---------------------------------------------------------------------------
// The sounds. The peaks set how loud they are compared with each other.

/// Partials of a struck wooden or metal bar, as in a toy glockenspiel.
const BELL: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 0.22),
    (2.0, 0.25, 0.12),
    (3.01, 0.12, 0.07),
    (5.4, 0.05, 0.03),
];

/// A sine that glides from one frequency to another within `glide` seconds.
fn slide(from: f32, to: f32, glide: f32) -> impl FnMut(f32) -> f32 {
    let mut phase = 0.0;
    move |time| {
        let frequency = to + (from - to) * (-time / glide).exp();
        phase += TAU * frequency / RATE as f32;
        phase.sin()
    }
}

fn pop(semitones: f32) -> Clip {
    let base = note(69.0 + semitones);
    let mut canvas = Canvas::new(0.13, RATE);
    let mut tone = slide(base * 0.55, base * 1.35, 0.022);
    canvas.add(0.0, 0.13, |t| tone(t) * envelope(t, 0.004, 0.028));
    canvas.finish(0.2)
}

fn plink(semitones: f32) -> Clip {
    let mut canvas = Canvas::new(0.7, RATE);
    canvas.tone(0.0, note(72.0 + semitones), 1.0, 0.003, &BELL);
    canvas.finish(0.17)
}

fn boop() -> Clip {
    let mut canvas = Canvas::new(0.36, RATE);
    for (start, midi) in [(0.0, 57.0), (0.11, 52.0)] {
        let mut tone = slide(note(midi) * 1.06, note(midi), 0.03);
        canvas.add(start, 0.25, |t| tone(t) * envelope(t, 0.012, 0.05));
    }
    canvas.finish(0.22)
}

/// A lid snapping shut, then three rising notes.
fn chime() -> Clip {
    let mut canvas = Canvas::new(1.3, RATE);
    let mut noise = Noise::new(11);
    let mut band = BandPass::default();
    canvas.add(0.0, 0.08, |t| {
        2.5 * band.filter(noise.sample(), 1_900.0, 0.5, RATE) * envelope(t, 0.001, 0.010)
    });
    let mut knock = slide(320.0, 170.0, 0.015);
    canvas.add(0.0, 0.15, |t| 0.9 * knock(t) * envelope(t, 0.002, 0.025));
    for (start, midi) in [(0.10, 79.0), (0.19, 84.0), (0.28, 88.0)] {
        canvas.tone(start, note(midi), 0.6, 0.003, &BELL);
    }
    canvas.finish(0.26)
}

/// Tape pulled off its roll, faster and faster, then torn off.
fn tape() -> Clip {
    const PULL: f32 = 0.42;
    let mut canvas = Canvas::new(0.62, RATE);
    let mut noise = Noise::new(23);
    let mut band = BandPass::default();
    let mut ratchet = 0.0;
    canvas.add(0.0, PULL, |t| {
        let progress = t / PULL;
        // The glue lets go in quick little jerks.
        ratchet += TAU * (55.0 + 75.0 * progress) / RATE as f32;
        let jerks = 0.6 + 0.4 * ratchet.sin();
        let hiss = band.filter(noise.sample(), 900.0 + 1_700.0 * progress, 0.55, RATE);
        let fade = (t / 0.03).min((PULL - t) / 0.005).clamp(0.0, 1.0);
        hiss * jerks * (0.55 + 0.45 * progress) * fade
    });
    let mut noise = Noise::new(37);
    let mut band = BandPass::default();
    canvas.add(PULL, 0.18, |t| {
        1.5 * band.filter(noise.sample(), 3_200.0 - 6_000.0 * t, 0.7, RATE)
            * envelope(t, 0.002, 0.030)
    });
    canvas.finish(0.24)
}

fn thunk() -> Clip {
    let mut canvas = Canvas::new(0.4, RATE);
    let mut body = slide(165.0, 82.0, 0.035);
    canvas.add(0.0, 0.4, |t| body(t) * envelope(t, 0.004, 0.075));
    // Small speakers can't play the body, so give the wood a voice as well.
    let mut wood = slide(330.0, 235.0, 0.02);
    canvas.add(0.0, 0.2, |t| 0.45 * wood(t) * envelope(t, 0.003, 0.035));
    let mut noise = Noise::new(41);
    let mut band = BandPass::default();
    canvas.add(0.0, 0.06, |t| {
        0.8 * band.filter(noise.sample(), 650.0, 0.8, RATE) * envelope(t, 0.002, 0.012)
    });
    canvas.finish(0.42)
}

/// Small metal discs: their partials don't line up, which makes them clink.
const COIN: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 0.09),
    (1.51, 0.5, 0.06),
    (2.76, 0.35, 0.04),
    (4.1, 0.15, 0.02),
];

fn coins() -> Clip {
    let mut canvas = Canvas::new(COINS_DELAY + 0.75, RATE);
    for (start, midi, level) in [
        (0.0, 96.0, 0.8),
        (0.07, 100.0, 1.0),
        (0.12, 98.0, 0.6),
        (0.19, 103.0, 0.9),
        (0.27, 100.0, 0.5),
        (0.33, 108.0, 0.4),
    ] {
        canvas.tone(COINS_DELAY + start, note(midi), level, 0.002, &COIN);
    }
    canvas.finish(0.13)
}

/// A cash register's "cha-ching", then a rising fanfare.
fn purchase() -> Clip {
    let mut canvas = Canvas::new(2.4, RATE);
    let mut noise = Noise::new(53);
    for (start, level) in [(0.0, 0.7), (0.07, 1.0)] {
        let mut band = BandPass::default();
        canvas.add(start, 0.07, |t| {
            level
                * 2.0
                * band.filter(noise.sample(), 2_400.0, 0.5, RATE)
                * envelope(t, 0.002, 0.014)
        });
    }
    for midi in [96.0, 100.0] {
        canvas.tone(
            0.15,
            note(midi),
            0.5,
            0.002,
            &[(1.0, 1.0, 0.2), (2.76, 0.3, 0.08)],
        );
    }
    for (start, midi) in [(0.50, 67.0), (0.62, 72.0), (0.74, 76.0)] {
        canvas.tone(start, note(midi), 0.6, 0.012, &BRASS);
    }
    for midi in [67.0, 72.0, 76.0, 79.0] {
        canvas.tone(0.88, note(midi), 0.42, 0.015, &LONG_BRASS);
    }
    canvas.finish(0.32)
}

/// A soft toy trumpet.
const BRASS: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 0.13),
    (2.0, 0.45, 0.10),
    (3.0, 0.25, 0.07),
    (4.0, 0.10, 0.05),
];
const LONG_BRASS: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 0.36),
    (2.0, 0.40, 0.25),
    (3.0, 0.20, 0.16),
    (4.0, 0.08, 0.10),
];

/// The big one: a short tune on bells and toy trumpets.
fn jingle() -> Clip {
    const BEAT: f32 = 0.16;
    let mut canvas = Canvas::new(JINGLE_DELAY + 4.0, RATE);
    // C C C | E . G . | F A | G C' (held)
    let tune = [
        (0.0, 72.0),
        (1.0, 72.0),
        (2.0, 76.0),
        (3.0, 79.0),
        (5.0, 77.0),
        (6.0, 81.0),
        (7.0, 79.0),
        (8.0, 83.0),
    ];
    for (beat, midi) in tune {
        let start = JINGLE_DELAY + beat * BEAT;
        canvas.tone(start, note(midi), 0.5, 0.012, &BRASS);
        canvas.tone(start, note(midi + 12.0), 0.35, 0.003, &BELL);
    }
    for (beat, midi) in [
        (0.0, 48.0),
        (3.0, 52.0),
        (5.0, 53.0),
        (7.0, 55.0),
        (10.0, 48.0),
    ] {
        canvas.tone(
            JINGLE_DELAY + beat * BEAT,
            note(midi),
            0.6,
            0.012,
            &LONG_BRASS,
        );
    }
    let end = JINGLE_DELAY + 10.0 * BEAT;
    for midi in [64.0, 67.0, 72.0, 76.0] {
        canvas.tone(end, note(midi), 0.32, 0.015, &LONG_BRASS);
    }
    // A sparkling run up over the last chord.
    for (index, midi) in [84.0, 88.0, 91.0, 96.0, 100.0, 103.0]
        .into_iter()
        .enumerate()
    {
        canvas.tone(end + 0.07 * index as f32, note(midi), 0.25, 0.003, &BELL);
    }
    canvas.finish(0.34)
}

#[cfg(test)]
mod tests {
    use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};

    use super::*;

    const FRAME: Duration = Duration::from_millis(20);

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
            CorePlugin,
        ))
        .init_asset::<Clip>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .add_plugins(plugin);
        app.update();
        app
    }

    /// The names of the sounds that are playing, and their clips.
    fn playing(app: &mut App) -> Vec<(String, AssetId<Clip>)> {
        app.world_mut()
            .query_filtered::<(&Name, &AudioPlayer<Clip>), With<PlayingSfx>>()
            .iter(app.world())
            .map(|(name, player)| (name.to_string(), player.0.id()))
            .collect()
    }

    /// Sends a message, and returns the only sound it starts.
    fn sound_of<M: Message>(message: M) -> String {
        let mut app = test_app();
        app.world_mut().write_message(message);
        app.update();
        let playing = playing(&mut app);
        assert_eq!(playing.len(), 1, "{playing:?}");
        playing[0].0.clone()
    }

    #[test]
    fn every_message_makes_its_sound() {
        let entity = Entity::PLACEHOLDER;
        let kind = ItemKind(0);
        let (item, packing_box) = (entity, entity);
        let department = Department::Toys;

        assert_eq!(sound_of(ItemPickedUp { item, kind }), "Pop sound");
        let packed = ItemPacked {
            item,
            kind,
            packing_box,
            count: 3,
        };
        assert_eq!(sound_of(packed), "Plink sound");
        assert_eq!(sound_of(ItemRejected { item, packing_box }), "Boop sound");
        let rejected = BoxRejected {
            packing_box,
            spot: entity,
        };
        assert_eq!(sound_of(rejected), "Boop sound");
        assert_eq!(sound_of(PurchaseRefused), "Boop sound");
        assert_eq!(sound_of(BoxFilled { packing_box, kind }), "Chime sound");
        assert_eq!(sound_of(BoxTaped { packing_box, kind }), "Tape sound");
        assert_eq!(sound_of(BoxShelved { packing_box, kind }), "Thunk sound");
        assert_eq!(sound_of(CoinsEarned { amount: 5 }), "Coins sound");
        let kind = UpgradeKind::Shoes;
        assert_eq!(sound_of(UpgradeBought { kind }), "Purchase sound");
        assert_eq!(sound_of(DepartmentCompleted { department }), "Jingle sound");
    }

    #[test]
    fn each_packed_item_plays_the_next_note() {
        let mut app = test_app();
        let bank: Vec<_> = app.world().resource::<SfxBank>().0[Sfx::Plink as usize]
            .iter()
            .map(|(clip, _)| clip.id())
            .collect();
        assert_eq!(bank.len(), BOX_CAPACITY);
        assert!(PACKING_SCALE.is_sorted_by(|a, b| a < b));
        for count in 1..=BOX_CAPACITY {
            app.world_mut().write_message(ItemPacked {
                item: Entity::PLACEHOLDER,
                kind: ItemKind(0),
                packing_box: Entity::PLACEHOLDER,
                count,
            });
            app.update();
            assert!(
                playing(&mut app)
                    .iter()
                    .any(|(_, clip)| *clip == bank[count - 1])
            );
            // Long enough for the note to end.
            for _ in 0..60 {
                app.update();
            }
            assert!(playing(&mut app).is_empty());
        }
    }

    #[test]
    fn a_quick_series_is_thinned_out_and_gets_softer() {
        let mut app = test_app();
        for _ in 0..50 {
            app.world_mut().write_message(ItemPickedUp {
                item: Entity::PLACEHOLDER,
                kind: ItemKind(0),
            });
            app.update();
        }
        let mut volumes: Vec<_> = app
            .world_mut()
            .query::<(&PlayingSfx, &PlaybackSettings)>()
            .iter(app.world())
            .map(|(sfx, settings)| (sfx.age, settings.volume.to_linear()))
            .collect();
        volumes.sort_by_key(|(age, _)| *age);
        // The pops of the last 0.43 seconds, 0.06 seconds apart.
        assert!((6..=8).contains(&volumes.len()), "{volumes:?}");
        assert!(volumes[0].1 < 0.5, "{volumes:?}");
    }

    /// Mixes what the game would play, as the sound card does.
    #[test]
    fn everything_at_once_does_not_distort() {
        let entity = Entity::PLACEHOLDER;
        let kind = ItemKind(0);
        let (item, packing_box) = (entity, entity);
        // Holding to collect; holding to pack; and all messages in every frame.
        for (scene, limit) in [(0, 0.35), (1, 0.45), (2, 1.0)] {
            let mut app = test_app();
            let mut mix = vec![0.0_f32; RATE as usize * 10];
            for frame in 0..200_usize {
                let world = app.world_mut();
                let packed = ItemPacked {
                    item,
                    kind,
                    packing_box,
                    count: frame / 4 % BOX_CAPACITY + 1,
                };
                if scene != 1 {
                    world.write_message(ItemPickedUp { item, kind });
                }
                if scene != 0 {
                    world.write_message(packed);
                }
                if scene == 2 {
                    world.write_message(ItemRejected { item, packing_box });
                    world.write_message(BoxFilled { packing_box, kind });
                    world.write_message(BoxTaped { packing_box, kind });
                    world.write_message(BoxShelved { packing_box, kind });
                    world.write_message(CoinsEarned { amount: 1 });
                    world.write_message(UpgradeBought {
                        kind: UpgradeKind::Shoes,
                    });
                    world.write_message(DepartmentCompleted {
                        department: Department::Toys,
                    });
                }
                app.update();

                let start = (frame as f32 * FRAME.as_secs_f32() * RATE as f32) as usize;
                let mut query = app
                    .world_mut()
                    .query::<(&PlayingSfx, &AudioPlayer<Clip>, &PlaybackSettings)>();
                let clips = app.world().resource::<Assets<Clip>>();
                for (sfx, player, settings) in query.iter(app.world()) {
                    if sfx.age.is_zero() {
                        let volume = settings.volume.to_linear();
                        let samples = &clips.get(&player.0).unwrap().samples;
                        for (mixed, sample) in mix[start..].iter_mut().zip(samples.iter()) {
                            *mixed += sample * volume;
                        }
                    }
                }
            }
            // The music and ambience peak at 0.185 together.
            let peak = mix.iter().fold(0.0_f32, |max, s| max.max(s.abs())) + 0.185;
            assert!(peak < limit + 0.185, "scene {scene} peaks at {peak}");
            assert!(peak < 1.0, "scene {scene} distorts: {peak}");
        }
    }

    #[test]
    fn clips_are_clean() {
        for sfx in Sfx::ALL {
            for clip in sfx.clips() {
                let peak = clip.samples.iter().fold(0.0_f32, |max, s| max.max(s.abs()));
                assert!((0.1..0.5).contains(&peak), "{sfx:?} peaks at {peak}");
                // Silence at both ends, or the sound would click.
                assert!(clip.samples[0].abs() < 0.001, "{sfx:?} starts abruptly");
                let last = clip.samples[clip.samples.len() - 1];
                assert!(last.abs() < 0.001, "{sfx:?} stops abruptly");
                let mean = clip.samples.iter().sum::<f32>() / clip.samples.len() as f32;
                assert!(mean.abs() < 0.01, "{sfx:?} is off centre by {mean}");
            }
        }
    }
}
