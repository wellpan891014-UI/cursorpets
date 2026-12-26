# Sound sources / 音效授权记录

Muse 所提供的来源说明（待匹配实际处理过程，不能视为完整权利证明）：
- meow.wav: [Meow.ogg](https://commons.wikimedia.org/wiki/File:Meow.ogg), cat Silas, Dan Crosby / Dcrosby, [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). Normalized.
- fall.wav: pitch-lowered derivative of meow.wav; same CC BY-SA 3.0 requirements; source and processing provenance pending.
- purr.wav: [Purring cat bertie.ogg](https://commons.wikimedia.org/wiki/File:Purring_cat_bertie.ogg), Jim Mowatt (jim_mowatt), PDSounds public-domain declaration. Excerpted/normalized. The earlier sound.rs comment named a different contributor; confirm processing/source.
- tap_left.wav / tap_right.wav: Muse states originally synthesized; actual generation script and waveform provenance pending.
- Roll: silent by confirmed design.

## 2026-12-26 verification
The project owner supplied CursorPets-缺失音效文件.zip locally. The included SOURCES.md matches the prior repository text byte-for-byte. Each WAV is mono, signed 16-bit PCM and has been parsed with Python wave. The archive and extracted WAVs remain local pending final provenance review. The hash inventory is evidence of the received version, not proof of authorship.

| File | bytes | SHA-256 |
|---|---:|---|
| fall.wav | 338598 | fe1e55fe92216adb79eb953b41385ff75bb2751b22aa4f088cbe2f252c45b19c |
| meow.wav | 34424 | 8cfd968f71933144b7279a591039dcf67574052a3f85b0396566161597d2518f |
| purr.wav | 83744 | 0eef9321496bc757f2863a833cbbcc8f77df8ec4865cf9b9e898959748b87d14 |
| tap_left.wav | 4012 | add0b6a4fe6676f87d8f7301250d0196551f9b3bf1f42439c73cb804af1f388c |
| tap_right.wav | 4012 | f5bd453b7ce0daa3cae0d46dc8f40a253f643ba9dfc4cf25b216cbcf073f3ab4 |

CC BY-SA recordings/adaptations require attribution, a license link, a description of changes and the appropriate same-license terms. Do not publish recordings or their derivatives under a conflicting license. Preserve the upstream MIT license separately. Before commercial distribution, verify original recording matches, processing steps, license requirements and any other rights. Do not distribute the WAVs from this repository until reviewed. Local test may use the exact supplied WAVs in assets/ alongside the executable; absent files use Muse's existing procedural test fallback and are not the accepted product sound.
