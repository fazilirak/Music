# F-EQ PRO — Third-party notices

Original F-EQ PRO code and artwork: Copyright © 2026 FAZIL IRAK.
All rights reserved. The original binary product is licensed under
`EULA-FREEWARE.txt`; its original source code remains proprietary.
Third-party components retain their own copyrights and applicable licences.
The product EULA does not restrict rights granted by those licences.

## Components in the Windows distribution

Full accompanying texts are copied unchanged from the dependencies used by
the validated build. `licenses/LICENSE-INDEX.json` records their SHA256 hashes.

| Component | Licence route | Accompanying file in binary package |
| --- | --- | --- |
| JUCE 8.0.12 | JUCE 8 EULA; Starter for an eligible owner, otherwise the appropriate paid tier | `licenses/JUCE-LICENSE.md` |
| CLAP JUCE extensions, Paul Walker | MIT | `licenses/CLAP-JUCE-LICENSE.md` |
| CLAP, Alexandre Bique and contributors | MIT | `licenses/CLAP-LICENSE.txt` |
| CLAP helpers, Alexandre Bique and contributors | MIT | `licenses/CLAP-HELPERS-LICENSE.txt` |
| Steinberg VST3 SDK, including base, pluginterfaces and public.sdk | MIT (locally bundled SDK) | `licenses/VST3-LICENSE.txt`, `VST3-BASE-LICENSE.txt`, `VST3-PLUGINTERFACES-LICENSE.txt`, `VST3-PUBLIC-SDK-LICENSE.txt` |
| HarfBuzz | Old MIT; additional per-file notices preserved | `licenses/HARFBUZZ-COPYING.txt`, `HARFBUZZ-ADDITIONAL-NOTICES.txt` |
| SheenBidi, Copyright (C) 2014–2025 Muhammad Tayyab Akram | Apache-2.0 | `licenses/SHEENBIDI-LICENSE.txt`, `SHEENBIDI-NOTICE.txt` |
| libFLAC | BSD-style | `licenses/FLAC-LICENSE.txt` |
| Ogg / Vorbis | BSD-style | `licenses/OGG-VORBIS-LICENSE.txt`, `VORBIS-COPYING.txt` |
| Independent JPEG Group | IJG licence | `licenses/IJG-README.txt` |
| libpng | PNG Reference Library licence | `licenses/PNG-LICENSE.txt` |
| zlib | zlib licence | `licenses/ZLIB-LICENSE.txt`, `ZLIB-JUCE-CHANGES.txt` |
| PreSonus Plug-In Extensions | Public-domain dedication and AS IS disclaimer | `licenses/PRESONUS-NOTICE.txt` |

**This software is based in part on the work of the Independent JPEG Group.**

The JUCE copy incorporates changes to some bundled libraries. The original
FLAC/Ogg wrapper notices and zlib JUCE changes are retained. No new changes
to those libraries are introduced by the freeware packaging step.
These attributions do not imply endorsement by any dependency author.
VST is a trademark of Steinberg Media Technologies GmbH. No third-party
product logo or certification badge is supplied in this distribution.

## JUCE licensing

The closed-source distribution uses the JUCE 8 EULA route, not the AGPLv3
alternative. See [JUCE 8 EULA](https://juce.com/legal/juce-8-licence/).
Eligibility and any required developer seats remain the publisher's
responsibility. The product being free does not by itself establish JUCE
licence compliance. Recipients do not need a JUCE developer licence merely
to use the compiled plug-in in a DAW. Independent rights under the relevant
third-party terms, including JUCE EULA section 1.11 where applicable, remain
unaffected by the product EULA.

## Build tools and excluded targets

Only Windows x64 VST3, CLAP and Standalone binaries are supplied. AU, AAX,
AudioSuite, LV2, Android/Oboe and ASIO SDK targets are not distributed.
The build uses `JUCE_ASIO=0` by the dependency default; FLAC and Ogg/Vorbis
are enabled by their defaults. Web browser and curl integration are disabled.
Build-time CMake/Ninja/MSVC, test tools, pluginval, sanitizer runtimes, source
code, SDK headers, project audio samples and reference-product binaries are
not included. No freestanding JUCE framework or SDK is redistributed.

Microsoft Visual C++ v14 runtime libraries are external prerequisites, not
included in this ZIP; Microsoft provides them under its own terms. See
[Microsoft's supported downloads](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist).
