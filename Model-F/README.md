# Model F 0.4.2

Model F is a free, open-source circuit-modelled synthesizer developed by **Fazıl Irak**. The synth panel combines three oscillators, a 24 dB/octave transistor ladder filter and a note sequencer.

![Model F synth panel](docs/panel.png)

[GitHub release and matching sources](https://github.com/fazilirak/Music/releases/tag/Model-F-v0.4.2) · [Türkçe ürün sayfası](https://fazilirak.com/model-f/) · [English product page](https://fazilirak.com/model-f-english/)

## Record notes and control movements

The note sequencer holds ten patterns of up to sixteen steps. Choose a memory and arm REC. Play a note to start recording, or press PLAY to start the clock immediately.

- **Freestyle** captures note timing between steps and note lengths. Turning it off hides the off-grid notes until it is turned back on.
- **Motion Sequence** records supported synth control changes after a note pattern is in place. **Smooth** interpolates continuous values. **Clear Motion** erases only the control movements.
- The keyboard has 27 playable keys. The oscillator modes include paraphonic Poly, Unison, Octave, Fifth, Ring and Ring Polyphonic.

## Independent modulation

Open **Modulators** to use Multi EG, LFO and Step on six destinations: oscillator 1 pitch, oscillator 2 pitch, cutoff, resonance, pan and amplitude. LFO keyboard tracking offers Rate and Depth modes with five adjustable points per destination.

![Model F Modulators page](docs/modulators.png)

## Compatibility and verification

Sound Library includes 128 factory presets across Bass, Lead, Key, Pad, FX and Arp. Hold a note to hear the pitch and amplitude patterns in the Arp presets.

Earlier presets and sessions open with shared controls mapped to the new synth. Some patches will sound different. Global Tuning is stored with the DAW session, separately from presets.

Windows VST3 recording and playback of Freestyle and Motion Sequence were verified live in FL Studio 2026 for version 0.4.0. See the [0.4.2 release notes](docs/RELEASE-0.4.2.md) for the panel changes and the [0.4.1 release notes](docs/RELEASE-0.4.1.md) for preset verification.

## Türkçe

Model F 0.4.2 üç osilatörü, 24 dB/oktav transistor ladder filtreyi ve nota sequencer’ını antrasit bir panelde sunar. **Freestyle** nota başlangıçlarını ve sürelerini kaydeder. **Motion Sequence** kontrol hareketlerini paterne ekler. **Modulators** sayfasında altı hedef için bağımsız Multi EG, LFO ve Step kaynakları bulunur.

Sound Library’de Bass, Lead, Key, Pad, FX ve Arp kategorilerinde 128 fabrika preseti bulunur. Arp presetlerindeki perde ve ses seviyesi desenlerini duymak için bir notayı basılı tut.

Eski presetler ve oturumlar açılır. Ortak kontroller yeni motora eşlendiği için ton değişebilir. [Türkçe sürüm notları](docs/RELEASE-0.4.2.md#türkçe)

## Build and licences

The project uses Rust and NIH-plug. Use the pinned toolchain and Cargo.lock. On Windows, run `./build.ps1` for the VST3, CLAP and standalone builds.

Model F project code is GPL-3.0-or-later. Original third-party copyrights and licences apply, including Idle Foundry's CA-72 circuit DSP and the URW Gothic font terms. [Licence](LICENSE) · [Third-party notices](THIRD-PARTY-NOTICES.txt) · [Distribution requirements](docs/RELEASE-LICENSING.md)
