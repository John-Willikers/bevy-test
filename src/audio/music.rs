//! The relaxed background music and the faint hum of the warehouse. Both are
//! made in the background when the game starts and then loop forever.

use std::f32::consts::{PI, TAU};

use bevy::{
    audio::Volume,
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};

use super::synth::{Canvas, Clip, Noise, note};

/// Half the usual rate: the sounds are soft and dark, so nothing is lost.
const RATE: u32 = 24_000;

const BEAT: f32 = 60.0 / 76.0;
const BAR: f32 = 4.0 * BEAT;

/// One chord per bar, as MIDI notes. The first note is also the bass, an
/// octave lower.
const CHORDS: [[u8; 4]; 16] = [
    [48, 55, 59, 64], // Cmaj7
    [45, 52, 55, 60], // Am7
    [41, 53, 57, 64], // Fmaj7
    [43, 50, 59, 64], // G6
    [48, 55, 59, 64], // Cmaj7
    [40, 55, 59, 62], // Em7
    [41, 53, 57, 60], // F
    [43, 53, 59, 62], // G7
    [45, 52, 55, 60], // Am7
    [40, 52, 55, 62], // Em7
    [41, 53, 57, 64], // Fmaj7
    [48, 52, 55, 59], // Cmaj7
    [50, 53, 57, 60], // Dm7
    [43, 53, 57, 60], // G9sus
    [48, 52, 55, 62], // C add9
    [43, 53, 59, 62], // G7
];

/// The tune: (bar, beat, MIDI note). It leaves plenty of room, so it doesn't
/// wear out during a long tidy-up.
const TUNE: [(u8, f32, u8); 33] = [
    (0, 0.0, 76),
    (0, 1.5, 79),
    (0, 2.5, 76),
    (1, 0.0, 72),
    (1, 2.0, 74),
    (2, 0.0, 76),
    (2, 1.5, 72),
    (2, 3.0, 69),
    (3, 0.0, 71),
    (3, 1.5, 74),
    (4, 0.0, 76),
    (4, 1.5, 79),
    (4, 2.5, 83),
    (5, 0.0, 79),
    (5, 2.5, 74),
    (6, 0.0, 72),
    (6, 1.5, 69),
    (6, 2.5, 72),
    (7, 0.0, 74),
    (9, 1.0, 79),
    (9, 2.5, 76),
    (10, 0.0, 72),
    (10, 1.5, 76),
    (10, 3.0, 81),
    (11, 0.0, 79),
    (12, 0.0, 77),
    (12, 1.5, 76),
    (12, 2.5, 74),
    (13, 0.0, 72),
    (13, 2.0, 69),
    (14, 0.0, 67),
    (14, 1.5, 72),
    (14, 2.5, 74),
];

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, start_composing)
        .add_systems(Update, play_when_ready);
}

/// A loop that is still being made.
#[derive(Component)]
struct Composing(Task<Clip>);

fn start_composing(mut commands: Commands) {
    let pool = AsyncComputeTaskPool::get();
    commands.spawn((Name::new("Music"), Composing(pool.spawn(async { music() }))));
    commands.spawn((
        Name::new("Warehouse ambience"),
        Composing(pool.spawn(async { ambience() })),
    ));
}

fn play_when_ready(
    mut commands: Commands,
    mut clips: ResMut<Assets<Clip>>,
    mut composing: Query<(Entity, &mut Composing)>,
) {
    for (entity, mut composing) in &mut composing {
        if let Some(clip) = block_on(poll_once(&mut composing.0)) {
            commands.entity(entity).remove::<Composing>().insert((
                AudioPlayer(clips.add(clip)),
                // The clip itself loops.
                PlaybackSettings::ONCE.with_volume(Volume::Linear(1.0)),
            ));
        }
    }
}

fn music() -> Clip {
    /// A thumb piano, for the tune.
    const KALIMBA: [(f32, f32, f32); 3] = [(1.0, 1.0, 0.45), (2.0, 0.18, 0.2), (5.8, 0.06, 0.03)];
    /// A muffled electric piano, for the chords.
    const KEYS: [(f32, f32, f32); 2] = [(1.0, 1.0, 0.5), (2.0, 0.2, 0.25)];

    let mut canvas = Canvas::looping(CHORDS.len() as f32 * BAR, RATE);

    for (bar, chord) in CHORDS.iter().enumerate() {
        let start = bar as f32 * BAR;
        let notes = chord.map(|midi| note(f32::from(midi)));

        // A pad that swells and overlaps the next chord.
        let length = BAR * 1.3;
        for (voice, frequency) in notes.into_iter().enumerate() {
            // Two slightly different pitches make it shimmer.
            let detune = 1.0 + 0.0015 * (voice as f32 + 1.0);
            canvas.add(start, length, |t| {
                let swell = (PI * t / length).sin().powi(2);
                let tone = (TAU * frequency * t).sin() + (TAU * frequency * detune * t).sin();
                0.055 * swell * tone
            });
        }

        // Bass on the first and third beat. Its overtones keep it audible on
        // small speakers.
        for (beat, level) in [(0.0, 0.24), (2.5, 0.13)] {
            let partials = [(0.5, 1.0, 0.6), (1.0, 0.4, 0.4), (1.5, 0.12, 0.2)];
            canvas.tone(start + beat * BEAT, notes[0], level, 0.015, &partials);
        }

        // The chord broken up into rocking eighth notes, a bit behind the beat.
        for (step, voice) in [1, 2, 3, 2, 1, 3, 2, 3].into_iter().enumerate() {
            let swing = if step % 2 == 1 { 0.08 } else { 0.0 };
            let time = start + (step as f32 * 0.5 + swing) * BEAT;
            let level = if step % 4 == 0 { 0.10 } else { 0.07 };
            canvas.tone(time, notes[voice] * 2.0, level, 0.008, &KEYS);
        }
    }

    for (bar, beat, midi) in TUNE {
        let start = f32::from(bar) * BAR + beat * BEAT;
        canvas.tone(start, note(f32::from(midi)), 0.22, 0.005, &KALIMBA);
        // A quiet echo.
        let echo = start + 1.5 * BEAT;
        canvas.tone(echo, note(f32::from(midi)), 0.05, 0.02, &KALIMBA);
    }

    canvas.finish(0.15)
}

/// Air moving through a big hall, with a hint of a humming lamp.
fn ambience() -> Clip {
    const LENGTH: f32 = 20.0;
    const OVERLAP: f32 = 2.0;

    let mut canvas = Canvas::looping(LENGTH, RATE);
    let mut noise = Noise::new(71);
    let (mut low, mut lower) = (0.0, 0.0);
    // The end fades out over the start, which fades in, so the seam is gone.
    canvas.add(0.0, LENGTH + OVERLAP, |t| {
        low += 0.05 * (noise.sample() - low);
        lower += 0.05 * (low - lower);
        let fade = (t / OVERLAP)
            .min((LENGTH + OVERLAP - t) / OVERLAP)
            .clamp(0.0, 1.0);
        let breath = 0.8 + 0.2 * (TAU * 3.0 * t / LENGTH).sin();
        // Noise that doesn't match adds up by power, hence the square root.
        lower * breath * fade.sqrt()
    });
    canvas.add(0.0, LENGTH, |t| {
        0.004 * (TAU * 100.0 * t).sin() + 0.002 * (TAU * 200.0 * t).sin()
    });
    canvas.finish(0.035)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loops() -> [Clip; 2] {
        [music(), ambience()]
    }

    #[test]
    fn loops_have_no_seam() {
        for clip in loops() {
            // Playback goes on from the end to the start.
            let length = clip.samples.len();
            let around: Vec<_> = clip.decoder().skip(length - 1).take(2).collect();
            assert_eq!(around, [clip.samples[length - 1], clip.samples[0]]);
            let samples = &clip.samples;
            let biggest_step = samples
                .windows(2)
                .map(|pair| (pair[1] - pair[0]).abs())
                .fold(0.0, f32::max);
            let seam = (samples[0] - samples[samples.len() - 1]).abs();
            assert!(seam <= biggest_step, "{seam} > {biggest_step}");
        }
    }

    #[test]
    fn loops_are_quiet_and_never_silent() {
        for (clip, max) in loops().iter().zip([0.05, 0.02]) {
            // The loudness of every half second.
            for part in clip.samples.as_chunks::<{ RATE as usize / 2 }>().0 {
                let power = part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32;
                let loudness = power.sqrt();
                assert!((0.002..max).contains(&loudness), "{loudness}");
            }
        }
    }
}
