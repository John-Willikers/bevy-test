//! Makes sounds from sine waves and noise, so the game needs no audio files.

use std::{f32::consts::TAU, sync::Arc, time::Duration};

use bevy::{
    audio::{ChannelCount, Decodable, Sample, SampleRate, Source},
    prelude::*,
};

/// A mono sound, kept as plain samples so no Cargo feature for an audio
/// format is needed.
#[derive(Asset, TypePath, Debug, Clone)]
pub struct Clip {
    pub samples: Arc<[f32]>,
    pub rate: u32,
    /// Starts over at the end, forever. Play it with `PlaybackSettings::ONCE`:
    /// Bevy's own loop cuts the sound into pieces that are resampled one by
    /// one, which could be heard.
    pub loops: bool,
}

impl Clip {
    pub fn duration(&self) -> Duration {
        Duration::from_secs_f64(self.samples.len() as f64 / f64::from(self.rate))
    }
}

impl Decodable for Clip {
    type Decoder = ClipDecoder;

    fn decoder(&self) -> Self::Decoder {
        ClipDecoder {
            clip: self.clone(),
            position: 0,
        }
    }
}

#[derive(Clone)]
pub struct ClipDecoder {
    clip: Clip,
    position: usize,
}

impl Iterator for ClipDecoder {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.clip.loops && self.position >= self.clip.samples.len() {
            self.position = 0;
        }
        let sample = self.clip.samples.get(self.position).copied();
        self.position += 1;
        sample
    }
}

impl Source for ClipDecoder {
    /// `None` means that the format never changes, so the resampler never has
    /// to start over halfway.
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(self.clip.rate).unwrap_or(SampleRate::MIN)
    }

    fn total_duration(&self) -> Option<Duration> {
        (!self.clip.loops).then(|| self.clip.duration())
    }
}

/// The frequency of a MIDI note: 60 is middle C and 69 is 440 Hz.
pub fn note(midi: f32) -> f32 {
    440.0 * ((midi - 69.0) / 12.0).exp2()
}

/// A quick rise over `attack` seconds, then an exponential fade in which the
/// level drops to about a third every `decay` seconds.
pub fn envelope(time: f32, attack: f32, decay: f32) -> f32 {
    if time < attack {
        time / attack
    } else {
        (-(time - attack) / decay).exp()
    }
}

/// White noise that is the same in every run.
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    /// From -1 to 1.
    pub fn sample(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// Lets through what lies around a frequency, which may change per sample.
#[derive(Default)]
pub struct BandPass {
    low: f32,
    band: f32,
}

impl BandPass {
    /// A lower `damping` gives a narrower band.
    pub fn filter(&mut self, input: f32, frequency: f32, damping: f32, rate: u32) -> f32 {
        let step = 2.0 * (std::f32::consts::PI * frequency / rate as f32).sin();
        self.low += step * self.band;
        let high = input - self.low - damping * self.band;
        self.band += step * high;
        self.band * damping
    }
}

/// The samples of a sound while it is being put together.
pub struct Canvas {
    samples: Vec<f32>,
    rate: u32,
    /// What runs past the end continues at the start, for seamless loops.
    wraps: bool,
}

impl Canvas {
    pub fn new(seconds: f32, rate: u32) -> Self {
        Self {
            samples: vec![0.0; (seconds * rate as f32) as usize],
            rate,
            wraps: false,
        }
    }

    pub fn looping(seconds: f32, rate: u32) -> Self {
        Self {
            wraps: true,
            ..Self::new(seconds, rate)
        }
    }

    /// Mixes in `sound`, a function of the seconds since `start`.
    pub fn add(&mut self, start: f32, seconds: f32, mut sound: impl FnMut(f32) -> f32) {
        let first = (start * self.rate as f32) as usize;
        let count = (seconds * self.rate as f32) as usize;
        let length = self.samples.len();
        for index in 0..count {
            let mut target = first + index;
            if self.wraps {
                target %= length;
            } else if target >= length {
                break;
            }
            self.samples[target] += sound(index as f32 / self.rate as f32);
        }
    }

    /// A tone made of `partials`: (multiple of the frequency, level, decay).
    pub fn tone(
        &mut self,
        start: f32,
        frequency: f32,
        level: f32,
        attack: f32,
        partials: &[(f32, f32, f32)],
    ) {
        for &(multiple, partial_level, decay) in partials {
            let frequency = frequency * multiple;
            // Anything higher would fold back as a wrong, harsh tone.
            if frequency > self.rate as f32 * 0.45 {
                continue;
            }
            // After 7 decays the tone is 60 dB down and can stop unnoticed.
            self.add(start, attack + 7.0 * decay, |time| {
                level
                    * partial_level
                    * envelope(time, attack, decay)
                    * (TAU * frequency * time).sin()
            });
        }
    }

    /// Scales the loudest point to `peak`. Sounds that don't loop also get a
    /// short fade at both ends, so they never click.
    pub fn finish(mut self, peak: f32) -> Clip {
        if !self.wraps {
            let length = self.samples.len();
            let fade = (self.rate as usize / 200).min(length / 2);
            // The start is faded over a tenth of that, to keep it crisp.
            let fade_in = fade / 10;
            for index in 0..fade {
                self.samples[length - 1 - index] *= index as f32 / fade as f32;
            }
            for (index, sample) in self.samples[..fade_in].iter_mut().enumerate() {
                *sample *= index as f32 / fade_in as f32;
            }
        }
        let loudest = self.samples.iter().fold(0.0_f32, |max, s| max.max(s.abs()));
        if loudest > 0.0 {
            for sample in &mut self.samples {
                *sample *= peak / loudest;
            }
        }
        Clip {
            samples: self.samples.into(),
            rate: self.rate,
            loops: self.wraps,
        }
    }
}
