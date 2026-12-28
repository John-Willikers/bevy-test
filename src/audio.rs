//! Sounds, music and celebration effects. Everything here only reacts to the
//! shared messages and [`GameState`](crate::core::GameState).

mod effects;
mod music;
mod sfx;
mod synth;

use bevy::{audio::AddAudioSource, prelude::*};

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<synth::Clip>()
            .add_plugins((sfx::plugin, music::plugin, effects::plugin))
            .add_systems(
                // After Bevy has started this frame's sounds in `PostUpdate`.
                Last,
                follow_global_volume.run_if(resource_changed::<GlobalVolume>),
            );
    }
}

/// Bevy applies [`GlobalVolume`] only when a sound starts. This also applies a
/// change to the sounds that are already playing.
fn follow_global_volume(
    global: Res<GlobalVolume>,
    mut sinks: Query<(&PlaybackSettings, &mut AudioSink)>,
) {
    for (settings, mut sink) in &mut sinks {
        sink.set_volume(settings.volume * global.volume);
    }
}
