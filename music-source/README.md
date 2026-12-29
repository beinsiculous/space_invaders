# RU-D2 (Toast Busters Arcade Arrangement)

32-bar loopable D#-minor arcade arrangement of **RU-D2** for Toast Busters, CC0-1.0.
Every sound is original MIDI Evil synthesis, its settings fitted by measurement to the full
song; the bank holds no third-party samples or recordings.

## Structure & Harmony

- **120 BPM**, explicit **4/4**, **480 PPQ**, **32 bars** (`61440` ticks = `64.0` seconds exact).
- **Bars 1–4 (`Intro`):** `Intro Wah Sync` + the opening beat.
- **Bars 5–12 (`Main`):** `Nasty Bass` holding `D#2`, `Main Wah Sync`, and `Lead 303` lines A
  (bars 5–8) and B (bars 9–12).
- **Bars 13–16 (`Solo`):** `Lead 303` line B over the drums alone.
- **Bars 17–20 (`Wah Break`):** `Break Wah Sync` eighths, an octave up.
- **Bars 21–24 (`Build`):** the same with the four-bar `Droid Riser`.
- **Bars 25–32 (`Drop`):** `Drop 303 Sub` takes the low end and `Drop Max Nasty` the lead,
  ending cleanly at tick `61440`.

Each section is a slice of the full song's own bars.

Backing pitched material uses `[1, 3, 5, 6, 8, 10]` of D# minor (`droid_riser` is
written on `D#4`, so even its noise trigger stays in key). All seven cue tracks (`bones`,
`pluck`, `chime`, `bonus`, `hurt`, `stinger`, `jam`) stay in `{D#, G#, A#}` (`[3, 8, 10]`),
avoiding semitone (`1, 11`) and tritone (`6`) clashes against every backing pitch class.
Background track names never select any action part.

## Sources & Bank

The eight backing patches under `patches/`, `ru_d2_drums.evilkit`, `inserts.json` (each
backing instrument's pan and equalizer) and `arrangement.json` (every backing line as
`{bar: [[key, start tick, duration ticks], ...]}`) are authored files; edit them directly.
`compose.py` holds the cue notes and the four cue patches. **Running `compose.py` replaces
`ru_d2.evil`, the cue patches, `bank.json` and `render.json`.**

- The kit's samples are renders of MIDI Evil's `chiptune` pads with the song's levels and
  equalizer applied. A hit holds until its sample ends or its pad strikes again.
- Levels live in the patches and pads, never in instrument gain: the MIDI export also sends
  that gain as CC 7, so it would count twice.
- `droid_riser` keeps pitch tracking on, because the export sends an unpitched patch to the
  drum channel.

The eleven actions, four legacy SoundFont preset slots (`13` `glass_bones`, `71`
`spectral_reed`, `14` `halo_bells`, `32` `toast_thud`), and source ownership/order are
unchanged. `pluck` (`AtSongPosition`) tiles ticks `0..61440` with contiguous 120-tick
notes; all other parts use `Loop`, all `quantize: Off`.

Render recipe: seed `11700` plus instrument index, `32000` Hz, velocity `127`, master
gain `0.8`, exact per-key `max_ticks` zone sizing (total `71` WAV zones).
The backing zones stop just after their longest note, because the bank is near its limit;
`pack_soundfont.py` refuses one past 4 MiB.
Final bank size: **`4,101,664`** bytes (`ai_toast_busters.sf2`, `< 4 MiB`),
**`11,963`** bytes (`ai_toast_busters.mid`). Peak backing polyphony: **`8`** voices (`<= 8`).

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
