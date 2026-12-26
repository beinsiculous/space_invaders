# RU-D2 (Toast Busters Arcade Arrangement)

32-bar loopable D#-minor arcade arrangement of **RU-D2** for Toast Busters, CC0-1.0.
Synthesized exclusively with original MIDI Evil synthesis and MIDI Evil's built-in
synthesized `chiptune` drum kit; no third-party samples or recordings.

## Structure & Harmony

- **120 BPM**, explicit **4/4**, **480 PPQ**, **32 bars** (`61440` ticks = `64.0` seconds exact).
- **Bars 1–4 (`Intro`):** `Intro Wah Sync` motif + `chiptune` `SnareIn` / `HatsIn`.
- **Bars 5–12 (`Main`):** `Max Nasty` bass line (`D#2→A#2 | F#2→F2 | G#2→F2 | F#2→F2`)
  paired with `-1200c` `evil_303_sub` reinforcement and `Evil-303` `Lead 303` Patterns A/B.
- **Bars 13–16 (`Solo 303 Break`):** `Max Nasty` and sub drop out; `Lead 303` solos over
  `chiptune` break hits (`Crash`, `Rim`, `BeepHi`).
- **Bars 17–20 (`Wah Break`):** octave-up `Intro Wah Sync` break over `Tamb`/`Ride` rolls
  and droid `BeepHi`/`BeepLo` callouts.
- **Bars 21–24 (`Build`):** 4-bar `Droid Riser` (100% resonant 24 dB filtered white noise
  with 1-beat `SawUp` pumping LFO, triggered on `D#4` with `filter.key_tracking=false`)
  and `CL Lo`/`CL Hi` interlocking build pulses leading into the drop.
- **Bars 25–32 (`Drop`):** role flip — sustained `evil_303_sub` takes the low end while
  screaming `drop_nasty` takes the drop lead over full `chiptune` drums, ending cleanly
  at tick `61440`.

Backing pitched material uses D# minor `[0, 1, 3, 5, 6, 8, 10]` (note: `droid_riser`
uses `D#4` so even its noise trigger stays in key). All seven cue tracks (`bones`,
`pluck`, `chime`, `bonus`, `hurt`, `stinger`, `jam`) stay in `{D#, G#, A#}` (`[3, 8, 10]`),
avoiding semitone (`1, 11`) and tritone (`6`) clashes against every backing pitch class.
Background track names never select any action part.

## Sources & Bank

`ru_d2.evil` and the ten synth patches under `patches/` (plus built-in `chiptune` drums)
are editable MIDI Evil sources. **Running `compose.py` replaces hand-edited project and
patch sources.** Do so only when intentionally regenerating from the recipe.

The eleven actions, four legacy SoundFont preset slots (`13` `glass_bones`, `71`
`spectral_reed`, `14` `halo_bells`, `32` `toast_thud`), and source ownership/order are
unchanged. `pluck` (`AtSongPosition`) tiles ticks `0..61440` with contiguous 120-tick
notes; all other parts use `Loop`, all `quantize: Off`.

Render recipe: seed `11700` plus instrument index, `32000` Hz, velocity `127`, master
gain `0.8`, exact per-key `max_ticks` zone sizing (total `76` WAV zones). `chiptune`
percussion zones use natural pad durations strictly below `CHIP_SPECS` lengths.
Final bank size: **`4,083,860`** bytes (`ai_toast_busters.sf2`, `< 4 MiB`),
**`11,081`** bytes (`ai_toast_busters.mid`). Peak backing polyphony: **`5`** voices (`<= 8`).

## Rebuild and install

From `games/space_invaders` in the normal working-set sibling layout:

```sh
python3 music-source/compose.py
python3 music-source/build.py /tmp/invaders-build-a
python3 music-source/build.py /tmp/invaders-build-b
cmp /tmp/invaders-build-a/ai_toast_busters.mid /tmp/invaders-build-b/ai_toast_busters.mid
cmp /tmp/invaders-build-a/ai_toast_busters.sf2 /tmp/invaders-build-b/ai_toast_busters.sf2
cp /tmp/invaders-build-a/ai_toast_busters.mid assets/ai/music/ai_toast_busters.mid
cp /tmp/invaders-build-a/ai_toast_busters.sf2 assets/soundfonts/ai_toast_busters.sf2
cargo run --manifest-path ../../insiculous_2d/Cargo.toml -p editor --example remap_soundfont -- \
  assets ai/music/ai_toast_busters.mid soundfonts/ai_toast_busters.sf2 \
  'Original AI composition and MIDI Evil synthesis for Be Insiculous, 2026' CC0-1.0
```

Retain the old `.mid.ron` through export: native `SongDocument` remapping owns the map,
fingerprint, and provenance save. `assets/soundfonts/LICENSE` records CC0 provenance and
the bank SHA256. Same-platform fresh builds must match byte-for-byte.

## Auditions

```sh
python3 music-source/preview.py
```

Renders `129`-second `idle.wav`, `sparse.wav`, and `dense.wav` (two complete 64-second
loops plus one second) plus 8-second `demo-*.wav` and `isolated-*.wav` cues through the
real engine `Conductor` and limiter. All renders must report `clipped=0`,
`limited_samples=0`, zero non-finite/rejected/late/stale/silent triggers.
