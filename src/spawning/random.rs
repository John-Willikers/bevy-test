//! A small random generator (SplitMix64). It is our own so that a seed keeps
//! its layout, whatever happens in the libraries.

use std::f32::consts::TAU;

use bevy::prelude::*;

pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut bits = self.0;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        bits ^ (bits >> 31)
    }

    /// From 0 up to, but not including, 1.
    pub fn unit(&mut self) -> f32 {
        // As many bits as an f32 holds exactly.
        (self.next() >> 40) as f32 / (1u32 << 24) as f32
    }

    /// A whole number below `end`.
    pub fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    pub fn angle(&mut self) -> f32 {
        self.unit() * TAU
    }

    /// Any way round, all equally likely (Shoemake's method).
    pub fn rotation(&mut self) -> Quat {
        let share = self.unit();
        let (a, b) = (self.angle(), self.angle());
        let (low, high) = ((1.0 - share).sqrt(), share.sqrt());
        Quat::from_xyzw(low * a.sin(), low * a.cos(), high * b.sin(), high * b.cos()).normalize()
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}
