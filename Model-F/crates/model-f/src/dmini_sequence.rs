//! Sample-clocked note patterns. The audio and editor threads share atomic steps.

use crate::{
    dmini_motion::{self, Motion, SavedMotion, Values},
    params::ModelFParams,
};
use nih_plug::params::persist::PersistentField;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::Relaxed};

pub const STEPS: usize = 16;
pub const BANKS: usize = 10;
pub const CHANNEL: u8 = 16;
pub const FREESTYLE_CHANNEL: u8 = 17;
pub const PLAY: u8 = 1;
pub const RECORD: u8 = 2;
pub const IDLE_STEP: u8 = STEPS as u8;
pub const FREESTYLE: u8 = 1;
pub const MOTION: u8 = 2;
pub const SMOOTH: u8 = 4;
const NOTES_PER_STEP: usize = 12;
const TICKS: u32 = 1024;
type PatternBank = [[u32; STEPS]; BANKS];
type SavedNotes = [[u32; NOTES_PER_STEP]; STEPS];

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SavedBank {
    Current {
        notes: PatternBank,
        performance: Vec<SavedPattern>,
    },
    Legacy(PatternBank),
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SavedPattern {
    flags: u8,
    motion: SavedMotion,
    freestyle: SavedNotes,
}

#[derive(Debug, Default)]
struct Performance {
    flags: AtomicU8,
    motion: Motion,
    freestyle: [[AtomicU32; NOTES_PER_STEP]; STEPS],
}

impl Performance {
    fn clear_notes(&self) {
        for note in self.freestyle.iter().flatten() {
            note.store(0, Relaxed);
        }
    }
}

#[derive(Debug)]
pub struct Bank {
    patterns: [[AtomicU32; STEPS]; BANKS],
    performance: Box<[Performance; BANKS]>,
    pub transport: AtomicU8,
    pub step: AtomicU8,
}

impl Default for Bank {
    fn default() -> Self {
        Self {
            patterns: Default::default(),
            performance: Default::default(),
            transport: AtomicU8::new(0),
            step: AtomicU8::new(IDLE_STEP),
        }
    }
}

impl Bank {
    pub fn read(&self, bank: usize, step: usize) -> u32 {
        self.patterns[bank][step].load(Relaxed)
    }

    pub fn clear(&self, bank: usize) {
        for step in &self.patterns[bank] {
            step.store(0, Relaxed);
        }
        self.performance[bank].clear_notes();
        self.clear_motion(bank);
    }

    pub fn flags(&self, bank: usize) -> u8 {
        self.performance[bank].flags.load(Relaxed)
    }

    pub fn toggle(&self, bank: usize, flag: u8) {
        self.performance[bank].flags.fetch_xor(flag, Relaxed);
    }

    pub fn clear_motion(&self, bank: usize) {
        self.performance[bank].motion.clear();
    }

    pub fn has_motion(&self, bank: usize, step: usize) -> bool {
        self.performance[bank].motion.has_step(step)
    }

    pub fn has_notes(&self, bank: usize, step: usize) -> bool {
        self.read(bank, step) != 0
            || self.performance[bank].freestyle[step].iter().any(|note| {
                let note = TimedNote(note.load(Relaxed));
                note.present() && (self.flags(bank) & FREESTYLE != 0 || note.offset() == 0)
            })
    }
}

impl<'a> PersistentField<'a, SavedBank> for Bank {
    fn set(&self, bank: SavedBank) {
        self.transport.store(0, Relaxed);
        let (notes, performance) = match bank {
            SavedBank::Current { notes, performance } => (notes, performance),
            SavedBank::Legacy(notes) => (notes, Vec::new()),
        };
        for (destination, pattern) in self.patterns.iter().zip(notes) {
            for (step, value) in destination.iter().zip(pattern) {
                step.store(value & 0x00ff_ffff, Relaxed);
            }
        }
        let mut saved = performance.into_iter();
        for pattern in self.performance.iter() {
            if let Some(saved) = saved.next() {
                pattern
                    .flags
                    .store(saved.flags & (FREESTYLE | MOTION | SMOOTH), Relaxed);
                pattern.motion.load(saved.motion);
                for (destination, source) in pattern
                    .freestyle
                    .iter()
                    .flatten()
                    .zip(saved.freestyle.into_iter().flatten())
                {
                    let note = TimedNote(source);
                    destination.store(
                        if note.present()
                            && note.key() < 128
                            && note.duration() <= STEPS as u32 * TICKS
                        {
                            source
                        } else {
                            0
                        },
                        Relaxed,
                    );
                }
            } else {
                pattern.flags.store(0, Relaxed);
                pattern.motion.clear();
                pattern.clear_notes();
            }
        }
    }

    fn map<F: Fn(&SavedBank) -> R, R>(&self, read: F) -> R {
        read(&SavedBank::Current {
            notes: std::array::from_fn(|bank| std::array::from_fn(|step| self.read(bank, step))),
            performance: self
                .performance
                .iter()
                .map(|pattern| SavedPattern {
                    flags: pattern.flags.load(Relaxed),
                    motion: pattern.motion.save(),
                    freestyle: pattern.freestyle.each_ref().map(|step| {
                        step.each_ref().map(|note| {
                            let value = TimedNote(note.load(Relaxed));
                            if value.present() { value.0 } else { 0 }
                        })
                    }),
                })
                .collect(),
        })
    }
}

fn notes(step: u32) -> impl Iterator<Item = u8> {
    step.to_le_bytes()
        .into_iter()
        .take(3)
        .filter(|&value| (1..=128).contains(&value))
        .map(|value| value - 1)
}

#[derive(Debug, Clone, Copy, Default)]
struct TimedNote(u32);

impl TimedNote {
    fn new(key: u8, offset: u32) -> Self {
        Self(u32::from(key + 1) | (offset << 8))
    }
    fn key(self) -> u8 {
        (self.0 as u8).saturating_sub(1)
    }
    fn offset(self) -> u32 {
        (self.0 >> 8) & (TICKS - 1)
    }
    fn duration(self) -> u32 {
        self.0 >> 18
    }
    fn present(self) -> bool {
        self.0 as u8 != 0 && self.duration() != 0
    }
}

#[derive(Debug, Clone, Copy)]
struct Capture {
    tick: u64,
    step: usize,
    slot: usize,
    note: TimedNote,
}

#[derive(Debug)]
struct TimedPlayback {
    queue: [TimedNote; NOTES_PER_STEP],
    next: usize,
    off: [u64; 128],
    next_off: u64,
}

impl Default for TimedPlayback {
    fn default() -> Self {
        Self {
            queue: Default::default(),
            next: NOTES_PER_STEP,
            off: [u64::MAX; 128],
            next_off: u64::MAX,
        }
    }
}

impl TimedPlayback {
    fn load(&mut self, step: &[AtomicU32; NOTES_PER_STEP]) {
        self.queue = step.each_ref().map(|note| TimedNote(note.load(Relaxed)));
        self.queue.sort_unstable_by_key(|note| {
            if note.present() && note.key() < 128 {
                note.offset()
            } else {
                u32::MAX
            }
        });
        self.next = 0;
    }

    fn upcoming(&self, step_start: u64) -> u64 {
        self.queue
            .get(self.next)
            .filter(|note| note.present() && note.key() < 128)
            .map_or(u64::MAX, |note| step_start + u64::from(note.offset()))
    }

    fn release(&mut self, now: u64, mut emit: impl FnMut(u8, u8, bool)) {
        if self.next_off > now {
            return;
        }
        for (key, off) in self.off.iter_mut().enumerate() {
            if *off != u64::MAX && *off <= now {
                *off = u64::MAX;
                emit(FREESTYLE_CHANNEL, key as u8, false);
            }
        }
        self.next_off = *self.off.iter().min().unwrap_or(&u64::MAX);
    }

    fn boundary(
        &mut self,
        start: u64,
        now: u64,
        freestyle: bool,
        mut emit: impl FnMut(u8, u8, bool),
    ) {
        self.release(now, &mut emit);
        while self.upcoming(start) <= now {
            let note = self.queue[self.next];
            self.next += 1;
            if !freestyle && note.offset() != 0 {
                continue;
            }
            let key = note.key();
            if self.off[usize::from(key)] != u64::MAX {
                emit(FREESTYLE_CHANNEL, key, false);
            }
            emit(FREESTYLE_CHANNEL, key, true);
            let off = start + u64::from(note.offset()) + u64::from(note.duration());
            self.off[usize::from(key)] = off.max(now + 1);
            self.next_off = self.next_off.min(self.off[usize::from(key)]);
        }
    }
}

#[derive(Debug)]
pub struct Player {
    state: u8,
    bank: usize,
    length: usize,
    step: usize,
    sounding: u32,
    period: f64,
    until_next: f64,
    until_off: f64,
    serial_step: u64,
    recorded_at: [u64; STEPS],
    flags: u8,
    timed: TimedPlayback,
    captures: [Option<Capture>; 128],
    previous_motion: Option<Values>,
    has_motion: bool,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            state: 0,
            bank: 0,
            length: STEPS,
            step: STEPS,
            sounding: 0,
            period: 1.0,
            until_next: 0.0,
            until_off: f64::INFINITY,
            serial_step: 0,
            recorded_at: [0; STEPS],
            flags: 0,
            timed: TimedPlayback::default(),
            captures: [None; 128],
            previous_motion: None,
            has_motion: false,
        }
    }
}

impl Player {
    pub fn configure(
        &mut self,
        params: &ModelFParams,
        rate: f64,
        mut emit: impl FnMut(u8, u8, bool),
    ) {
        let bank = params.dmini_seq_bank.value() as usize - 1;
        let length = params.dmini_seq_length.value() as usize;
        let state = if params.dmini() {
            params.dmini_sequences.transport.load(Relaxed)
        } else {
            0
        };
        let storage = &params.dmini_sequences;
        let flags = storage.flags(bank);
        if state & PLAY == 0 || self.bank != bank || self.length != length {
            if self.step != STEPS {
                self.stop(storage, &mut emit);
            }
        } else {
            if self.state & RECORD != 0
                && self.flags & FREESTYLE != 0
                && (state & RECORD == 0 || flags & FREESTYLE == 0)
            {
                self.finish_captures(storage);
            }
            if flags & FREESTYLE == 0 && self.flags & FREESTYLE != 0 {
                self.timed.release(u64::MAX, &mut emit);
            }
        }
        self.bank = bank;
        self.length = length;
        self.state = state;
        self.flags = flags;
        self.has_motion =
            flags & MOTION != 0 && (0..length).any(|step| storage.has_motion(bank, step));
        let multiplier = [1.0, 2.0, 4.0][params.dmini_seq_scale.value() as usize];
        let period = (rate * 15.0 / f64::from(params.dmini_tempo.value()) * multiplier).max(1.0);
        self.until_next *= period / self.period;
        self.until_off *= period / self.period;
        self.period = period;
    }

    pub fn stop(&mut self, bank: &Bank, mut emit: impl FnMut(u8, u8, bool)) {
        self.finish_captures(bank);
        for note in notes(std::mem::take(&mut self.sounding)) {
            emit(CHANNEL, note, false);
        }
        self.timed.release(u64::MAX, &mut emit);
        self.state = 0;
        self.step = STEPS;
        self.serial_step = 0;
        self.recorded_at.fill(0);
        self.until_next = 0.0;
        self.until_off = f64::INFINITY;
        self.previous_motion = None;
        bank.step.store(IDLE_STEP, Relaxed);
    }

    pub fn start_on_note(&mut self, bank: &Bank, emit: impl FnMut(u8, u8, bool)) {
        if self.state == RECORD {
            self.state = PLAY | RECORD;
            bank.transport.store(self.state, Relaxed);
            self.boundary(bank, emit);
        }
    }

    pub fn boundary(&mut self, bank: &Bank, mut emit: impl FnMut(u8, u8, bool)) {
        if self.state & PLAY == 0 {
            return;
        }
        if self.until_off <= 0.0 || self.until_next <= 0.0 {
            for note in notes(std::mem::take(&mut self.sounding)) {
                emit(CHANNEL, note, false);
            }
            self.until_off = f64::INFINITY;
        }
        if self.until_next <= 0.0 {
            if self.step != STEPS {
                let start = self.step_start();
                self.timed.boundary(
                    start,
                    start + u64::from(TICKS) - 1,
                    self.flags & FREESTYLE != 0,
                    &mut emit,
                );
            }
            self.step = if self.step == STEPS {
                0
            } else {
                self.serial_step += 1;
                (self.step + 1) % self.length
            };
            bank.step.store(self.step as u8, Relaxed);
            self.sounding = bank.read(self.bank, self.step);
            for note in notes(self.sounding) {
                emit(CHANNEL, note, true);
            }
            self.timed
                .load(&bank.performance[self.bank].freestyle[self.step]);
            self.until_next += self.period;
            self.until_off = self.until_next - (0.4 * self.period).max(1.0);
        }
        self.timed.boundary(
            self.step_start(),
            self.tick_at().floor() as u64,
            self.flags & FREESTYLE != 0,
            emit,
        );
    }

    fn step_start(&self) -> u64 {
        self.serial_step * u64::from(TICKS)
    }

    fn fraction(&self) -> f64 {
        (1.0 - self.until_next / self.period).clamp(0.0, 1.0)
    }

    fn tick_at(&self) -> f64 {
        self.step_start() as f64 + self.fraction() * f64::from(TICKS)
    }

    pub fn record(&mut self, bank: &Bank, note: u8, on: bool) {
        if self.state & RECORD == 0 || self.step == STEPS || note > 127 {
            return;
        }
        self.finish_note(bank, note);
        if !on {
            return;
        }
        if self.flags & FREESTYLE != 0 {
            let offset = (self.fraction() * f64::from(TICKS))
                .round()
                .min(f64::from(TICKS - 1)) as u32;
            let note_value = TimedNote::new(note, offset);
            let entries = &bank.performance[self.bank].freestyle[self.step];
            let slot = entries
                .iter()
                .position(|entry| {
                    let existing = TimedNote(entry.load(Relaxed));
                    existing.present() && existing.key() == note && existing.offset() == offset
                })
                .or_else(|| entries.iter().position(|entry| entry.load(Relaxed) == 0));
            if let Some(slot) = slot {
                entries[slot].store(note_value.0, Relaxed);
                self.captures[usize::from(note)] = Some(Capture {
                    tick: self.step_start() + u64::from(offset),
                    step: self.step,
                    slot,
                    note: note_value,
                });
            }
            return;
        }

        let ahead = usize::from(self.fraction() >= 0.5);
        let target = (self.step + ahead) % self.length;
        let take = self.serial_step + 1 + ahead as u64;
        let step = &bank.patterns[self.bank][target];
        let mut chord = if self.recorded_at[target] == take {
            step.load(Relaxed).to_le_bytes()
        } else {
            [0; 4]
        };
        self.recorded_at[target] = take;
        let note = note + 1;
        if !chord[..3].contains(&note)
            && let Some(empty) = chord[..3].iter_mut().find(|value| **value == 0)
        {
            *empty = note;
            step.store(u32::from_le_bytes(chord), Relaxed);
        }
    }

    fn finish_note(&mut self, bank: &Bank, note: u8) {
        let Some(capture) = self.captures[usize::from(note)].take() else {
            return;
        };
        let duration = (self.tick_at().round() as u64)
            .saturating_sub(capture.tick)
            .clamp(1, self.length as u64 * u64::from(TICKS) - 1) as u32;
        let point = &bank.performance[self.bank].freestyle[capture.step][capture.slot];
        let _ = point.compare_exchange(
            capture.note.0,
            capture.note.0 | (duration << 18),
            Relaxed,
            Relaxed,
        );
    }

    fn finish_captures(&mut self, bank: &Bank) {
        for key in 0..128 {
            self.finish_note(bank, key);
        }
    }

    pub fn observe_motion(&mut self, bank: &Bank, live: Values) {
        let previous = self.previous_motion.replace(live);
        if self.state == (PLAY | RECORD)
            && self.flags & MOTION != 0
            && self.step < self.length
            && previous.is_some_and(|old| old != live)
            && (0..self.length).any(|step| bank.has_notes(self.bank, step))
        {
            bank.performance[self.bank]
                .motion
                .record(self.step, previous.unwrap(), live);
            self.has_motion = true;
        }
    }

    pub fn motion(&self, bank: &Bank) -> Option<[Option<f32>; dmini_motion::LANES]> {
        (self.state == PLAY && self.has_motion && self.step < self.length).then(|| {
            bank.performance[self.bank].motion.values(
                self.step,
                self.fraction() as f32,
                self.length,
                self.flags & SMOOTH != 0,
            )
        })
    }

    pub fn next_in(&self) -> usize {
        if self.state & PLAY == 0 {
            usize::MAX
        } else {
            let timed = self
                .timed
                .upcoming(self.step_start())
                .min(self.timed.next_off);
            let until_timed = (timed as f64 - self.tick_at()) * self.period / f64::from(TICKS);
            let next = self.until_next.min(self.until_off).min(until_timed);
            let next = if self.has_motion && self.flags & SMOOTH != 0 {
                next.min(32.0)
            } else {
                next
            };
            next.ceil().max(1.0) as usize
        }
    }

    pub fn advance(&mut self, samples: usize) {
        if self.state & PLAY != 0 {
            self.until_next -= samples as f64;
            self.until_off -= samples as f64;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chord_recording_round_trips_and_plays_with_a_gate() {
        let params = ModelFParams::dmini_defaults();
        let bank = &params.dmini_sequences;
        let mut player = Player::default();
        bank.transport.store(PLAY | RECORD, Relaxed);
        player.configure(&params, 1000.0, |_, _, _| {});
        player.boundary(bank, |_, _, _| {});
        for note in [48, 55, 60, 60, 65] {
            player.record(bank, note, true);
        }
        let state = bank.map(|state| serde_json::to_string(state).unwrap());
        let restored = Bank::default();
        restored.set(serde_json::from_str(&state).unwrap());
        assert_eq!(notes(restored.read(0, 0)).collect::<Vec<_>>(), [48, 55, 60]);
        assert_eq!(restored.transport.load(Relaxed), 0);
        let mut output = Vec::new();
        player.stop(bank, |_, _, _| {});
        bank.transport.store(PLAY, Relaxed);
        player.configure(&params, 1000.0, |_, _, _| {});
        player.boundary(bank, |_, note, on| output.push((note, on)));
        player.advance(player.next_in());
        player.boundary(bank, |_, note, on| output.push((note, on)));
        assert_eq!(
            output,
            [
                (48, true),
                (55, true),
                (60, true),
                (48, false),
                (55, false),
                (60, false)
            ]
        );
    }

    #[test]
    fn freestyle_plays_substep_timing_and_durations_after_roundtrip_and_toggle() {
        let first = ModelFParams::dmini_defaults();
        let bank = &first.dmini_sequences;
        bank.toggle(0, FREESTYLE);
        let mut player = Player::default();
        bank.transport.store(RECORD, Relaxed);
        player.configure(&first, 1024.0, |_, _, _| {});
        assert_eq!(player.next_in(), usize::MAX);
        player.start_on_note(bank, |_, _, _| {});
        assert_eq!(bank.transport.load(Relaxed), PLAY | RECORD);
        player.advance(23);
        player.record(bank, 60, true);
        player.advance(27);
        player.record(bank, 60, false);
        let state = bank.map(|state| serde_json::to_string(state).unwrap());
        let restored = ModelFParams::dmini_defaults();
        let bank = &restored.dmini_sequences;
        bank.set(serde_json::from_str(&state).unwrap());
        assert_eq!(bank.flags(0), FREESTYLE);

        bank.toggle(0, FREESTYLE);
        let mut play = Player::default();
        bank.transport.store(PLAY, Relaxed);
        play.configure(&restored, 1024.0, |_, _, _| {});
        play.boundary(bank, |_, _, _| panic!("no note on the grid"));
        play.advance(play.next_in());
        play.boundary(bank, |_, _, _| panic!("off-grid note is hidden"));

        play.stop(bank, |_, _, _| {});
        bank.toggle(0, FREESTYLE);
        play.configure(&restored, 1024.0, |_, _, _| {});
        play.boundary(bank, |_, _, _| panic!("note starts later"));
        assert_eq!(play.next_in(), 23);
        play.advance(23);
        let mut events = Vec::new();
        play.boundary(bank, |channel, note, on| events.push((channel, note, on)));
        assert_eq!(play.next_in(), 27);
        play.advance(27);
        play.boundary(bank, |channel, note, on| events.push((channel, note, on)));
        assert_eq!(
            events,
            [
                (FREESTYLE_CHANNEL, 60, true),
                (FREESTYLE_CHANNEL, 60, false)
            ]
        );
    }

    #[test]
    fn motion_overdub_can_be_cleared_without_losing_legacy_notes() {
        let p = ModelFParams::dmini_defaults();
        let bank = &p.dmini_sequences;
        let mut notes = [[0; STEPS]; BANKS];
        notes[0][0] = 61;
        let legacy = serde_json::to_string(&notes).unwrap();
        bank.set(serde_json::from_str(&legacy).unwrap());
        bank.toggle(0, MOTION);
        bank.transport.store(PLAY | RECORD, Relaxed);
        let mut player = Player::default();
        player.configure(&p, 1024.0, |_, _, _| {});
        player.boundary(bank, |_, _, _| {});
        let base = dmini_motion::live(&p);
        player.observe_motion(bank, base);
        assert!(!bank.has_motion(0, 0));
        let mut changed = base;
        changed[dmini_motion::Lane::Cutoff as usize] = -3.0;
        player.observe_motion(bank, changed);
        bank.transport.store(PLAY, Relaxed);
        player.configure(&p, 1024.0, |_, _, _| {});
        let mut controls = p.controls();
        crate::dmini::apply_motion(&mut controls, base, player.motion(bank).unwrap());
        assert!((controls.panel.cutoff - 0.2).abs() < 1e-12);
        assert_eq!(p.cutoff.value(), base[dmini_motion::Lane::Cutoff as usize]);
        bank.clear_motion(0);
        assert!(!bank.has_motion(0, 0));
        assert_eq!(bank.read(0, 0), 61);
    }
}
