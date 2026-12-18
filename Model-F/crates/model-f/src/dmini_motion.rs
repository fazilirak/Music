//! Motion is stored as sparse control changes on the pattern's step grid.

use crate::{dmini_sequence::STEPS, params::ModelFParams};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

#[derive(Clone, Copy)]
pub enum Lane {
    Detune,
    Noise,
    NoiseColor,
    Cutoff,
    Contour,
    Attack,
    Decay,
    Sustain,
    Release,
    Volume,
    LfoRate,
    LfoWave,
    LfoSync,
    ModDepth,
    OscMod,
    FilterMod,
}

pub const LANES: usize = 16;
const EMPTY: u32 = f32::NAN.to_bits();
const SWITCHES: [Lane; 6] = [
    Lane::NoiseColor,
    Lane::Release,
    Lane::LfoWave,
    Lane::LfoSync,
    Lane::OscMod,
    Lane::FilterMod,
];
pub type Values = [f32; LANES];
pub type SavedMotion = [[Option<f32>; STEPS]; LANES];

pub fn live(p: &ModelFParams) -> Values {
    [
        p.dmini_detune.value(),
        p.noise.value(),
        p.noise_color.value(),
        p.cutoff.value(),
        p.contour.value(),
        p.attack.value(),
        p.decay.value(),
        p.sustain.value(),
        p.release.value(),
        p.volume.value(),
        p.dmini_lfo_rate.value(),
        p.dmini_lfo_wave.value(),
        p.dmini_lfo_sync.value(),
        p.mod_depth.value(),
        p.osc_mod.value(),
        p.filter_mod.value(),
    ]
}

#[derive(Debug)]
pub struct Motion {
    lanes: [[AtomicU32; STEPS]; LANES],
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            lanes: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU32::new(EMPTY))),
        }
    }
}

fn read(point: &AtomicU32) -> Option<f32> {
    let value = f32::from_bits(point.load(Relaxed));
    value.is_finite().then_some(value)
}

impl Motion {
    pub fn save(&self) -> SavedMotion {
        self.lanes.each_ref().map(|lane| lane.each_ref().map(read))
    }

    pub fn load(&self, values: SavedMotion) {
        for (lane, values) in self.lanes.iter().zip(values) {
            for (point, value) in lane.iter().zip(values) {
                point.store(
                    value
                        .filter(|value| value.is_finite())
                        .map_or(EMPTY, f32::to_bits),
                    Relaxed,
                );
            }
        }
    }

    pub fn clear(&self) {
        self.load([[None; STEPS]; LANES]);
    }

    pub fn record(&self, step: usize, previous: Values, live: Values) {
        for (points, (old, new)) in self.lanes.iter().zip(previous.into_iter().zip(live)) {
            if old != new {
                points[step].store(new.to_bits(), Relaxed);
            }
        }
    }

    pub fn has_step(&self, step: usize) -> bool {
        self.lanes
            .iter()
            .any(|points| read(&points[step]).is_some())
    }

    pub fn values(
        &self,
        step: usize,
        fraction: f32,
        length: usize,
        smooth: bool,
    ) -> [Option<f32>; LANES] {
        std::array::from_fn(|lane| {
            let points = &self.lanes[lane];
            let (back, from) = (0..length).find_map(|offset| {
                read(&points[(length + step - offset) % length]).map(|value| (offset, value))
            })?;
            if !smooth || SWITCHES.iter().any(|switch| *switch as usize == lane) {
                return Some(from);
            }
            let (forward, to) = (1..=length).find_map(|offset| {
                read(&points[(step + offset) % length]).map(|value| (offset, value))
            })?;
            let phase = (back as f64 + f64::from(fraction)) / (back + forward) as f64;
            Some((f64::from(from) * (1.0 - phase) + f64::from(to) * phase) as f32)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_only_motion_and_interpolates_across_loop_end() {
        let motion = Motion::default();
        let mut live = [0.0; LANES];
        let previous = live;
        live[Lane::Cutoff as usize] = -2.0;
        live[Lane::OscMod as usize] = 1.0;
        motion.record(3, previous, live);
        let previous = live;
        live[Lane::Cutoff as usize] = 2.0;
        live[Lane::OscMod as usize] = 0.0;
        motion.record(1, previous, live);
        let held = motion.values(0, 0.0, 4, false);
        let smooth = motion.values(0, 0.0, 4, true);
        assert_eq!(held[Lane::Cutoff as usize], Some(-2.0));
        assert_eq!(smooth[Lane::Cutoff as usize], Some(0.0));
        assert_eq!(smooth[Lane::OscMod as usize], Some(1.0));
        assert_eq!(smooth[Lane::Sustain as usize], None);
    }
}
