//! Synth control routing into the CA-72 circuit voice.

use crate::{
    dmini_motion::{LANES, Lane, Values},
    engine::Controls,
    params::ModelFParams,
};
use model_f_core::{
    tuning::Range,
    voice::{ContourKnobs, Jacks, OscPanel, Waveform},
};

pub const MODES: [&str; 6] = ["POLY", "UNISON", "OCTAVE", "FIFTH", "RING", "RING POLY"];
pub const WAVES: [&str; 6] = [
    "TRIANGLE",
    "RAMP",
    "SAW",
    "SQUARE",
    "MEDIUM PULSE",
    "NARROW PULSE",
];
pub const SCALES: [&str; 6] = ["32′", "16′", "8′", "4′", "2′", "1′"];
pub const LFO_WAVES: [&str; 4] = ["SAW", "TRIANGLE", "SQUARE", "RANDOM"];

pub fn migrate_legacy(get: impl Fn(&str) -> Option<f32>) -> [(&'static str, f32); 5] {
    let read = |id, fallback: f32| get(id).filter(|value| value.is_finite()).unwrap_or(fallback);
    [
        ("dmini_enabled", 1.0),
        ("dmini_mode", [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 1.0][read("mode", 6.0).round().clamp(0.0, 6.0) as usize]),
        ("dmini_scale", read("octave", 2.0).round().clamp(0.0, 5.0)),
        ("dmini_wave", read("waveform", 2.0).round().clamp(0.0, 5.0)),
        ("dmini_detune", read("detune", 0.0).clamp(0.0, 100.0)),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    pub paraphonic: bool,
    pub third_cents: f64,
    rate: f64,
    depth: f64,
    wave: usize,
    reset_on_note: bool,
    pitch: bool,
    filter: bool,
}

pub fn rate(position: f32) -> f64 {
    0.065 * libm::pow(200.0 / 0.065, f64::from(position))
}

pub fn controls(params: &ModelFParams) -> Controls {
    let mode = params.dmini_mode.value() as usize;
    let scale = params.dmini_scale.value() as usize;
    let detune = f64::from(params.dmini_detune.value());
    let (second, third) = match mode {
        2 => (12.0, -12.0),
        3 => (7.0, -7.0),
        _ => (0.0, 0.0),
    };
    let ring = matches!(mode, 4 | 5);
    let transpose = if scale == 5 { 12.0 } else { 0.0 };
    let mut controls = Controls {
        dmini: Some(Config {
            paraphonic: mode == 0,
            third_cents: (transpose + third) * 100.0 - detune,
            rate: rate(params.dmini_lfo_rate.value()),
            depth: f64::from(params.mod_depth.value()) / 10.0,
            wave: params.dmini_lfo_wave.value() as usize,
            reset_on_note: params.dmini_lfo_sync.value() > 0.5,
            pitch: params.osc_mod.value() > 0.5,
            filter: params.filter_mod.value() > 0.5,
        }),
        mseg: crate::mseg::Config::from_params(params),
        modulators: crate::modulators::Config::from_params(params),
        transpose,
        interval: second + detune / 100.0,
        global_cents: 1200.0 * libm::log2(f64::from(params.global_tuning.value()) / 440.0),
        ring,
        poly: mode == 5,
        voices: 3,
        volume: f64::from(params.volume.value()) / 10.0,
        full_output: true,
        ..Controls::default()
    };
    let panel = &mut controls.panel;
    let range = [
        Range::R32,
        Range::R16,
        Range::R8,
        Range::R4,
        Range::R2,
        Range::R2,
    ][scale];
    let waveform = [
        Waveform::Triangle,
        Waveform::Ramp,
        Waveform::Sawtooth,
        Waveform::Square,
        Waveform::WideRectangle,
        Waveform::NarrowRectangle,
    ][params.dmini_wave.value() as usize];
    for (index, osc) in panel.osc.iter_mut().enumerate() {
        *osc = OscPanel {
            range,
            waveform,
            on: !ring || index < 2,
            volume: 0.55,
            freq: 0.5,
        };
    }
    panel.cutoff = f64::from(params.cutoff.value() + 5.0) / 10.0;
    panel.emphasis = f64::from(params.emphasis.value()) / 10.0;
    panel.contour_amount = f64::from(params.contour.value()) / 10.0;
    panel.keyboard_control_1 = false;
    let contour = ContourKnobs {
        attack: f64::from(params.attack.value()) / 10.0,
        decay: f64::from(params.decay.value()) / 10.0,
        sustain: f64::from(params.sustain.value()) / 10.0,
    };
    panel.filter_contour = contour;
    panel.loudness_contour = contour;
    panel.decay = params.release.value() > 0.5;
    panel.noise_on = params.noise.value() > 0.0;
    panel.noise_volume = f64::from(params.noise.value()) / 10.0;
    panel.noise_pink = params.noise_color.value() > 0.5;
    controls
}

/// Apply pattern motion to the circuit controls without writing any host parameter.
pub fn apply_motion(controls: &mut Controls, base: Values, motion: [Option<f32>; LANES]) {
    let Some(config) = &mut controls.dmini else {
        return;
    };
    let get = |lane: Lane, low: f32, high: f32| {
        motion[lane as usize].map(|value| f64::from(value.clamp(low, high)))
    };
    let switch = |lane| get(lane, 0.0, 1.0).map(|value| value > 0.5);
    if let Some(detune) = get(Lane::Detune, -100.0, 100.0) {
        let difference = detune - f64::from(base[Lane::Detune as usize]);
        config.third_cents -= difference;
        controls.interval += difference / 100.0;
    }
    if let Some(noise) = get(Lane::Noise, 0.0, 10.0) {
        controls.panel.noise_on = noise > 0.0;
        controls.panel.noise_volume = noise / 10.0;
    }
    if let Some(pink) = switch(Lane::NoiseColor) {
        controls.panel.noise_pink = pink;
    }
    if let Some(cutoff) = get(Lane::Cutoff, -5.0, 5.0) {
        controls.panel.cutoff = (cutoff + 5.0) / 10.0;
    }
    if let Some(contour) = get(Lane::Contour, 0.0, 10.0) {
        controls.panel.contour_amount = contour / 10.0;
    }
    let contour = &mut controls.panel.filter_contour;
    if let Some(attack) = get(Lane::Attack, 0.0, 10.0) {
        contour.attack = attack / 10.0;
    }
    if let Some(decay) = get(Lane::Decay, 0.0, 10.0) {
        contour.decay = decay / 10.0;
    }
    if let Some(sustain) = get(Lane::Sustain, 0.0, 10.0) {
        contour.sustain = sustain / 10.0;
    }
    controls.panel.loudness_contour = *contour;
    if let Some(release) = switch(Lane::Release) {
        controls.panel.decay = release;
    }
    if let Some(volume) = get(Lane::Volume, 0.0, 10.0) {
        controls.volume = volume / 10.0;
    }
    if let Some(position) = get(Lane::LfoRate, 0.0, 1.0) {
        config.rate = rate(position as f32);
    }
    if let Some(wave) = get(Lane::LfoWave, 0.0, 3.0) {
        config.wave = wave.round() as usize;
    }
    if let Some(sync) = switch(Lane::LfoSync) {
        config.reset_on_note = sync;
    }
    if let Some(depth) = get(Lane::ModDepth, 0.0, 10.0) {
        config.depth = depth / 10.0;
    }
    if let Some(pitch) = switch(Lane::OscMod) {
        config.pitch = pitch;
    }
    if let Some(filter) = switch(Lane::FilterMod) {
        config.filter = filter;
    }
}

#[derive(Debug)]
pub struct Lfo {
    phase: f64,
    random: u32,
    held: f64,
}

impl Default for Lfo {
    fn default() -> Self {
        Self {
            phase: 0.0,
            random: 0x9e37_79b9,
            held: 0.0,
        }
    }
}

impl Lfo {
    pub fn note_on(&mut self, config: Option<Config>) {
        if config.is_some_and(|config| config.reset_on_note) {
            self.phase = 0.0;
            self.next_random();
        }
    }

    fn next_random(&mut self) {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        self.held = 2.0 * f64::from(self.random) / f64::from(u32::MAX) - 1.0;
    }

    pub fn tick(&mut self, config: Config, rate: f64, jacks: &mut Jacks) {
        let value = match config.wave {
            0 => 1.0 - 2.0 * self.phase,
            1 => 1.0 - 4.0 * (self.phase - 0.5).abs(),
            2 => {
                if self.phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            _ => self.held,
        };
        self.phase += config.rate / rate;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.next_random();
        }
        let value = value * config.depth;
        if config.pitch {
            for cents in &mut jacks.detune {
                *cents += value * 1200.0;
            }
        }
        if config.filter {
            jacks.cutoff += value * 2.0;
        }
    }
}
