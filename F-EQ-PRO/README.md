# F-EQ PRO

**FAZIL IRAK’s flagship EQ & dynamics processor.**

**Shape the tone. Control the dynamics.**

![F-EQ PRO — 24-band EQ and dynamics](assets/f-eq-pro.png)

F-EQ PRO by **FAZIL IRAK** brings a 24-band equalizer, Dynamic EQ and Spectral Dynamics into a spacious, interactive workspace. Use Clean for transparent tone shaping, or add colour with Gentle, Warm and Tape Saturation.

**Freeware · Closed source · Windows x64 / macOS Universal · Version 0.6.6**

[**Download free — Windows x64**](https://github.com/fazilirak/Music/releases/download/F-EQ-PRO-v0.6.6/F-EQ-PRO-Freeware-Windows-0.6.6-r1.zip) · [Release notes](https://github.com/fazilirak/Music/releases/tag/F-EQ-PRO-v0.6.6) · [Installation](#installation--windows-x64) · [Product website](https://fazilirak.com/f-eq-pro-english/) · [Türkçe ürün sayfası](https://fazilirak.com/f-eq-pro/)

[**Download free — macOS Universal (Apple Silicon + Intel)**](https://github.com/fazilirak/Music/releases/download/F-EQ-PRO-v0.6.6/F-EQ-PRO-Freeware-macOS-0.6.6-r1.zip)

macOS builds are ad-hoc signed, **not Developer ID signed or notarized**. macOS may block opening/loading them; see the installation notes below.

## Features

- **Up to 24 bands:** Bell, Low/High Shelf, Low/High Cut, Notch, Band Pass, Tilt Shelf, Flat Tilt and All Pass. Cut slopes from 12 to 96 dB/oct in 12 dB steps.
- **Dynamic EQ:** independent threshold, ratio, attack, release, knee and range on supported bell, shelf and tilt filters. Downward/upward compression, downward/upward expansion and range-limited gating.
- **Spectral Dynamics:** frequency-bin processing for more selective control within a band's region, with Standard, Fine and Deep resolution choices.
- **Sidechain control:** external triggering, independent detector filtering and sidechain audition. External sidechain routing depends on the host.
- **Stereo, Mid, Side, Left and Right processing:** choose each band's destination; channel-view controls help keep the graph readable.
- **Three phase modes:** Zero Latency, Natural Phase and Linear Phase. Zero Latency with Clean and Dynamic EQ provides a zero-added-latency path; other processing choices can add latency.
- **Four character choices:** Clean, Gentle, Warm and Tape Saturation. Use Output > Drive to adjust colour. Tape is an original tape-inspired saturation model, not a calibrated copy of a named machine.
- **Interactive editing:** draw an EQ curve with EQ Sketch, grab spectrum peaks, select and move multiple bands, and use the optional piano keyboard.
- **EQ Match:** build an EQ starting point from captured input or a WAV/AIFF/FLAC reference file.
- **Spectrum analysis:** Pre, Post and external views, selectable resolution, display range, tilt, speed and Freeze.
- **Everyday workflow:** A/B comparison, Undo/Redo, EQ reset, presets, band solo, Delta listening, polarity inversion, wet/dry mix and MIDI Learn for the active band's frequency/gain/Q.
- **Personalised workspace:** resizable window, several skins and remembered skin/window size. Compact band controls open beside the main EQ controls.

## Download

[**Download F-EQ PRO 0.6.6 — Windows x64**](https://github.com/fazilirak/Music/releases/download/F-EQ-PRO-v0.6.6/F-EQ-PRO-Freeware-Windows-0.6.6-r1.zip)

[SHA256 checksum](https://github.com/fazilirak/Music/releases/download/F-EQ-PRO-v0.6.6/F-EQ-PRO-Freeware-Windows-0.6.6-r1.zip.sha256.txt) · [Release notes](https://github.com/fazilirak/Music/releases/tag/F-EQ-PRO-v0.6.6)

Download **F-EQ-PRO-Freeware-Windows-0.6.6-r1.zip** from the release assets.

The ZIP contains **VST3, CLAP and Standalone** builds, the end-user licence and third-party notices. It does not contain the F-EQ PRO source code. A separate **macOS Universal** ZIP provides AU, VST3, CLAP and Standalone builds for Apple Silicon and Intel. Linux and AAX/AudioSuite builds are not included.

The `SHA256.json` inside the package lists file hashes. The separate `.zip.sha256.txt` asset checks the ZIP itself. Checksums verify integrity, not publisher identity.

GitHub's automatically generated **Source code (zip/tar.gz)** links are snapshots of this public Music repository; they are not F-EQ PRO source packages. Use the explicitly named Windows or macOS binary ZIP.

## Installation — Windows x64

1. Download and extract the ZIP. Read `EULA-FREEWARE.txt`.
2. Close any host using an older F-EQ PRO before replacing its files.
3. **VST3:** copy the entire `F-EQ PRO.vst3` folder, including `Contents`, into `C:\Program Files\Common Files\VST3\`.
4. **CLAP:** copy `F-EQ PRO.clap` into your host's configured CLAP search folder, commonly `C:\Program Files\Common Files\CLAP\`.
5. Reopen your DAW, rescan plug-ins and load F-EQ PRO. Choose the format your host supports; you do not need to install both.
6. **Standalone:** optionally run `F-EQ PRO.exe` from an extracted writable folder and select an audio device.

Copying into Program Files may require administrator permission. The ZIP does not install anything automatically.

If Windows reports a missing MSVCP140/VCRUNTIME140 DLL, install Microsoft's current **Visual C++ v14 x64 Redistributable** from the [official Microsoft download page](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist), then restart the host. The runtime installer is not included.

To uninstall, close the host, remove the files you copied and rescan. Your DAW sessions and user presets are not removed by these steps.

## Installation — macOS Universal

Requires macOS 11 or later. Download and extract [the macOS ZIP](https://github.com/fazilirak/Music/releases/download/F-EQ-PRO-v0.6.6/F-EQ-PRO-Freeware-macOS-0.6.6-r1.zip) and read the included EULA. [Mac ZIP SHA256](https://github.com/fazilirak/Music/releases/download/F-EQ-PRO-v0.6.6/F-EQ-PRO-Freeware-macOS-0.6.6-r1.zip.sha256.txt).

Close your DAW and copy the **entire bundle** into the matching user folder:

- **AU:** `~/Library/Audio/Plug-Ins/Components/F-EQ PRO.component`
- **VST3:** `~/Library/Audio/Plug-Ins/VST3/F-EQ PRO.vst3`
- **CLAP:** `~/Library/Audio/Plug-Ins/CLAP/F-EQ PRO.clap`
- **Standalone:** copy `F-EQ PRO.app` to Applications.

Use Finder → Go → Go to Folder to reach these paths; create missing folders and rescan plug-ins in your DAW. The standalone app requests audio-input permission and saves its session under `~/Library/Application Support/FAZIL IRAK/F-EQ PRO/`.

**Signing status:** these binaries are ad-hoc signed and are **not Apple Developer ID signed or notarized**. macOS may block downloaded bundles. Follow [Apple's guidance](https://support.apple.com/102445); this package does not change system security settings. Automated validation does not replace real DAW or listening acceptance.

## Licence and validation

This version is free for personal, educational and commercial audio work, under the [freeware EULA](EULA-FREEWARE.txt). Original F-EQ PRO source code remains proprietary. [Windows notices](THIRD_PARTY_NOTICES.md) and [macOS notices](THIRD_PARTY_NOTICES-macOS.md) retain their own terms.

The binary release passed automated DSP/host checks and VST3 pluginval strictness 10. These checks do not promise compatibility with every DAW or zero CPU deadline overruns. Listening evaluation and real DAW acceptance remain separate checks. Latency-changing mode choices wait until host playback stops.

Copyright © 2026 **FAZIL IRAK**. All rights reserved.

## Türkçe

F-EQ PRO; 24 bantlı EQ, dinamik EQ, spektral dinamik işleme ve dört karakter seçeneğini bir araya getirir. Windows x64 ve macOS Universal sürümleri kişisel ve ticari müzik çalışmalarında ücretsizdir; kaynak kodu kapalıdır. Yukarıdaki ücretsiz Windows ZIP'ini indirip arşivi çıkarın. VST3 klasörünün tamamını VST3 dizinine veya CLAP dosyasını hostunuzun CLAP dizinine kopyalayın ve eklentileri yeniden taratın. Ayrıntılı lisans ve kurulum bilgileri paketin içindedir.
