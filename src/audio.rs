//! Audio System for 3D Crossword Game
//!
//! This module handles sound effects for tactile feedback.

use bevy::prelude::*;

/// Plugin for audio systems
pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioSettings>()
            .add_message::<PlaySoundEvent>()
            .add_systems(Update, play_sound_effects);
    }
}

/// Audio settings resource
#[derive(Resource, Debug, Clone)]
pub struct AudioSettings {
    /// Master volume (0.0 - 1.0)
    pub master_volume: f32,
    /// Sound effects volume (0.0 - 1.0)
    pub sfx_volume: f32,
    /// Whether audio is enabled
    pub enabled: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master_volume: 0.8,
            sfx_volume: 1.0,
            enabled: true,
        }
    }
}

/// Sound effect types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    /// Soft pop when pressing a cube
    CubePress,
    /// Click when selecting a cube
    CubeSelect,
    /// Success sound when letter is correct
    LetterCorrect,
    /// Celebratory sound when word is complete
    WordComplete,
    /// Fanfare when puzzle is solved
    PuzzleComplete,
    /// Soft bounce sound
    CubeBounce,
}

/// Event to trigger a sound effect
#[derive(Event, Message, Debug, Clone)]
pub struct PlaySoundEvent {
    pub effect: SoundEffect,
    pub volume: f32,
}

impl PlaySoundEvent {
    pub fn new(effect: SoundEffect) -> Self {
        Self {
            effect,
            volume: 1.0,
        }
    }

    pub fn with_volume(effect: SoundEffect, volume: f32) -> Self {
        Self { effect, volume }
    }
}

/// System to play sound effects
/// Note: This is a placeholder - actual audio requires asset loading
fn play_sound_effects(
    mut events: MessageReader<PlaySoundEvent>,
    settings: Res<AudioSettings>,
) {
    if !settings.enabled {
        events.clear();
        return;
    }

    for event in events.read() {
        let _volume = event.volume * settings.sfx_volume * settings.master_volume;

        // Log the sound effect (actual audio playback requires loaded assets)
        match event.effect {
            SoundEffect::CubePress => {
                // Would play a soft "pop" sound
            }
            SoundEffect::CubeSelect => {
                // Would play a click sound
            }
            SoundEffect::LetterCorrect => {
                // Would play a success chime
            }
            SoundEffect::WordComplete => {
                // Would play a celebratory sound
            }
            SoundEffect::PuzzleComplete => {
                // Would play a fanfare
            }
            SoundEffect::CubeBounce => {
                // Would play a soft bounce
            }
        }
    }
}

/// Generate a simple procedural beep sound (for WASM compatibility)
/// Returns audio samples as f32 values
#[allow(dead_code)]
pub fn generate_beep(frequency: f32, duration_secs: f32, sample_rate: u32) -> Vec<f32> {
    let num_samples = (duration_secs * sample_rate as f32) as usize;
    let mut samples = Vec::with_capacity(num_samples);

    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        // Simple sine wave with envelope
        let envelope = if t < 0.01 {
            t / 0.01 // Attack
        } else if t > duration_secs - 0.05 {
            (duration_secs - t) / 0.05 // Release
        } else {
            1.0
        };
        let sample = (2.0 * std::f32::consts::PI * frequency * t).sin() * envelope * 0.3;
        samples.push(sample);
    }

    samples
}

/// Generate a "pop" sound effect
#[allow(dead_code)]
pub fn generate_pop_sound(sample_rate: u32) -> Vec<f32> {
    let duration = 0.08;
    let num_samples = (duration * sample_rate as f32) as usize;
    let mut samples = Vec::with_capacity(num_samples);

    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        // Frequency sweep from high to low
        let freq = 800.0 - (t / duration) * 600.0;
        // Quick decay envelope
        let envelope = (-t * 40.0).exp();
        let sample = (2.0 * std::f32::consts::PI * freq * t).sin() * envelope * 0.4;
        samples.push(sample);
    }

    samples
}

/// Generate a "success" chime sound
#[allow(dead_code)]
pub fn generate_success_sound(sample_rate: u32) -> Vec<f32> {
    let duration = 0.3;
    let num_samples = (duration * sample_rate as f32) as usize;
    let mut samples = Vec::with_capacity(num_samples);

    // Two-note ascending chime
    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        let freq = if t < duration / 2.0 { 523.25 } else { 659.25 }; // C5 to E5
        let envelope = (-t * 8.0).exp();
        let sample = (2.0 * std::f32::consts::PI * freq * t).sin() * envelope * 0.3;
        samples.push(sample);
    }

    samples
}
