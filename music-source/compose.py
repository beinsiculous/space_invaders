#!/usr/bin/env python3
"""Author RU-D2 (32-bar 120 BPM D#-minor loop) for Toast Busters.

The backing is authored data this script only references: the patches named in BACKING,
ru_d2_drums.evilkit, inserts.json and arrangement.json. Regeneration replaces the project,
the four cue patches and the bank recipes under music-source/.
"""
import json
from pathlib import Path

SOURCE = Path(__file__).resolve().parent
TPQ = 480
BAR = 4 * TPQ
LOOP_END = 32 * BAR
SAMPLE_RATE = 32000

DRUM_KIT = 'ru_d2_drums.evilkit'
# Backing patches and the lines in arrangement.json share these names: patch, program, track.
BACKING = [
    ('intro_wah_sync', 81, 'Intro Wah Sync'),
    ('main_wah_sync', 84, 'Main Wah Sync'),
    ('break_wah_sync', 85, 'Break Wah Sync'),
    ('nasty_bass', 80, 'Nasty Bass'),
    ('evil_303_sub', 39, 'Drop 303 Sub'),
    ('lead_303', 82, 'Lead 303'),
    ('drop_nasty', 83, 'Drop Max Nasty'),
    ('droid_riser', 122, 'Droid Riser'),
]


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


def note(key, tick, duration=120, velocity=110):
    return dict(pitch=int(key), start_tick=int(tick), duration_ticks=int(duration), velocity=int(velocity))


def osc(waveform, frequency=440.0, amplitude=1.0, detune_cents=0.0):
    return dict(
        waveform=waveform,
        start_frequency_hz=frequency,
        end_frequency_hz=frequency,
        amplitude=amplitude,
        detune_cents=detune_cents,
    )


def env(attack, decay, sustain, release=0.05):
    return dict(
        attack_seconds=attack,
        decay_seconds=decay,
        sustain_level=sustain,
        release_seconds=release,
    )


def low_pass(cutoff_hz, envelope_amount, resonance, stages=4, key_tracking=True, key_tracking_ratio=0.6):
    return dict(
        mode='low_pass',
        cutoff_hz=cutoff_hz,
        envelope_amount=envelope_amount,
        resonance=resonance,
        stages=stages,
        key_tracking=key_tracking,
        key_tracking_ratio=key_tracking_ratio,
    )


def synth_patch(name, seed, gain, envelope, duration_seconds=1.0, **extra):
    patch = dict(
        name=name,
        sample_rate=SAMPLE_RATE,
        seed=seed,
        gain=gain,
        duration_seconds=duration_seconds,
        pitch_tracking=True,
        envelope=envelope,
    )
    patch.update(extra)
    return patch


def main():
    patch_specs = [
        # Four legacy Toast Busters cue patches (programs 13, 71, 14, 32)
        (
            'glass_bones',
            13,
            synth_patch(
                'glass_bones',
                11706,
                0.82,
                env(0.002, 0.16, 0.0),
                oscillator_mode='ring2',
                oscillators=[
                    osc('fm_crystal', 440.0, 0.88, detune_cents=0.0),
                    osc('pulse30', 440.0, 0.84, detune_cents=700.0),
                ],
                filter=low_pass(2800.0, 1.45, 0.34, stages=4, key_tracking_ratio=0.6),
                filter_envelope=env(0.002, 0.16, 0.15),
                aux_envelope=dict(
                    envelope=env(0.006, 0.16, 0.0),
                    pitch_depth_cents=-420.0,
                ),
                lfo=dict(
                    rate_hz=8.82,
                    destination='pitch',
                    waveform='sine',
                    depth_cents=150.0,
                ),
            ),
        ),
        (
            'spectral_reed',
            71,
            synth_patch(
                'spectral_reed',
                11707,
                0.58,
                env(0.002, 0.24, 0.28),
                oscillator_mode='ring',
                oscillators=[
                    osc('square_triangle', 440.0, 0.86, detune_cents=700.0),
                    osc('saw_odd', 440.0, 0.84, detune_cents=0.0),
                ],
                filter=low_pass(2200.0, 1.4, 0.32, stages=4, key_tracking_ratio=0.55),
                filter_envelope=env(0.002, 0.24, 0.30),
                lfo=dict(
                    rate_hz=8.58,
                    destination='pitch',
                    waveform='sine',
                    depth_cents=45.0,
                ),
                waveshaper=dict(drive=1.6, contour=0.0, level=0.72),
            ),
        ),
        (
            'halo_bells',
            14,
            synth_patch(
                'halo_bells',
                11708,
                0.82,
                env(0.002, 0.26, 0.20),
                oscillator_mode='ring2',
                oscillators=[
                    osc('sine3', 440.0, 0.86, detune_cents=1200.0),
                    osc('square_triangle', 440.0, 0.82, detune_cents=700.0),
                ],
                filter=low_pass(2600.0, 1.6, 0.44, stages=4, key_tracking_ratio=0.7),
                filter_envelope=env(0.003, 0.24, 0.25),
                aux_envelope=dict(
                    envelope=env(0.012, 0.22, 0.0),
                    pitch_depth_cents=520.0,
                    filter_cutoff_depth_octaves=0.9,
                ),
                lfo=dict(
                    rate_hz=12.5,
                    phase_sync='key',
                    destination='pitch',
                    waveform='random_step',
                    depth_cents=360.0,
                ),
            ),
        ),
        (
            'toast_thud',
            32,
            synth_patch(
                'toast_thud',
                11709,
                0.62,
                env(0.001, 0.11, 0.0),
                oscillator_mode='sync',
                oscillators=[osc('square', 440.0, 0.95, detune_cents=8.0)],
                sync=dict(ratio=1.35, modulation_octaves=True, dc_block_hz=12.0),
                filter=low_pass(1850.0, 1.35, 0.24, stages=4, key_tracking_ratio=0.70),
                filter_envelope=env(0.001, 0.11, 0.0),
                waveshaper=dict(drive=1.8, contour=0.0, level=0.68),
            ),
        ),
    ]

    for name, _, patch in patch_specs:
        save(SOURCE / 'patches' / f'{name}.json', patch)

    arrangement = json.loads((SOURCE / 'arrangement.json').read_text())
    routing = json.loads((SOURCE / 'inserts.json').read_text())
    pads = json.loads((SOURCE / DRUM_KIT).read_text())['pads']

    specifications = (
        [(name, program, True) for name, program, _ in BACKING]
        + [('ru_d2_drums', 0, False)]
        + [(name, program, True) for name, program, _ in patch_specs]
    )
    first_cue = len(BACKING) + 1
    lines = {name for name, _, _ in specifications[:first_cue]}
    assert arrangement.keys() == lines, f'arrangement.json lines differ from the backing: {arrangement.keys() ^ lines}'
    bars = {int(bar) for line in arrangement.values() for bar in line}
    assert bars <= set(range(1, 33)), f'arrangement.json names bars outside 1-32: {sorted(bars)}'
    instruments = []
    for name, program, pitched in specifications:
        if pitched:
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='synth', patch=f'patches/{name}.json'),
                    midi_program=program,
                    gain=1.0,
                    **routing.get(name, dict(pan=0.0)),
                )
            )
        else:
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='drum_kit', kit=DRUM_KIT, base_note=36),
                    midi_program=0,
                    gain=1.0,
                    pan=0.0,
                )
            )

    tracks = [
        dict(name=name, instrument=instrument, notes=[])
        for name, instrument in [(track, index) for index, (_, _, track) in enumerate(BACKING)] + [
            ('RU-D2 Drums', len(BACKING)),
            ('bones', first_cue),
            ('pluck', first_cue + 3),
            ('chime', first_cue + 2),
            ('bonus', first_cue + 2),
            ('hurt', first_cue + 1),
            ('stinger', first_cue + 1),
            ('jam', first_cue + 1),
        ]
    ]
    backing_tracks, cue_tracks = tracks[:first_cue], tracks[first_cue:]
    t_bones, t_pluck, t_chime, t_bonus, t_hurt, t_stinger, t_jam = cue_tracks

    # arrangement.json holds each backing line as {bar: [[key, start tick, duration ticks], ...]}.
    for (name, _, _), track in zip(specifications, backing_tracks):
        for bar, line in arrangement[name].items():
            for key, start, duration in line:
                track['notes'].append(note(key, (int(bar) - 1) * BAR + start, duration, 127))

    # A drum hit holds until its sample ends or the same pad strikes again: the engine's
    # note-off releases every sounding voice of a key.
    drum_seconds = {36 + index: pad['gate_seconds'] for index, pad in enumerate(pads) if pad}
    unmapped = {hit['pitch'] for hit in backing_tracks[-1]['notes']} - drum_seconds.keys()
    assert not unmapped, f'{DRUM_KIT} has no pad for arrangement.json keys {sorted(unmapped)}'
    hits = sorted(backing_tracks[-1]['notes'], key=lambda hit: (hit['pitch'], hit['start_tick']))
    for hit, following in zip(hits, hits[1:] + [None]):
        ticks = min(120, int(drum_seconds[hit['pitch']] * 0.6 * 960))
        if following and following['pitch'] == hit['pitch']:
            ticks = min(ticks, following['start_tick'] - hit['start_tick'])
        assert ticks > 0, f'arrangement.json strikes pad {hit["pitch"]} twice at tick {hit["start_tick"]}'
        hit['duration_ticks'] = ticks

    # 7 Cue tracks harmonized to {D#, G#, A#} = [3, 8, 10] (zero semitones or tritones vs backing)
    for index, key in enumerate([75, 82, 80, 87]):
        t_bones['notes'].append(note(key, index * 240, 110, 118))
    for tick in range(0, LOOP_END, 120):
        t_pluck['notes'].append(note([51, 58, 56, 58][(tick // 480) % 4], tick, 120, 56))
    t_chime['notes'].append(note(51, 0, 360, 96))
    for key in [80, 82, 87]:
        t_bonus['notes'].append(note(key, 0, 360, 122))
    for key in [39, 46]:
        t_hurt['notes'].append(note(key, 0, 360, 120))
    for key in [75, 80, 82, 87]:
        t_stinger['notes'].append(note(key, 0, 480, 124))
    for index, key in enumerate([75, 80, 82, 70]):
        t_jam['notes'].append(note(key, index * 240, 100, 80))

    # Strict self-checks before writing project/bank files.
    backing_pcs = {entry['pitch'] % 12 for tr in backing_tracks if tr['instrument'] != len(BACKING) for entry in tr['notes']}
    cue_pcs = {entry['pitch'] % 12 for tr in cue_tracks for entry in tr['notes']}
    assert backing_pcs == {1, 3, 5, 6, 8, 10}, f'unexpected backing_pcs: {sorted(backing_pcs)}'
    assert cue_pcs == {3, 8, 10}, f'unexpected cue_pcs: {sorted(cue_pcs)}'
    for c in cue_pcs:
        for b in backing_pcs:
            assert (c + 12 - b) % 12 not in (1, 6, 11), f'clash cue={c} backing={b}'
    max_end = max(entry['start_tick'] + entry['duration_ticks'] for tr in tracks for entry in tr['notes'])
    assert max_end == LOOP_END, f'max_end={max_end}, expected {LOOP_END}'
    events = []
    for tr in backing_tracks:
        for entry in tr['notes']:
            events.append((entry['start_tick'], 1))
            events.append((entry['start_tick'] + entry['duration_ticks'], -1))
    events.sort(key=lambda pair: (pair[0], pair[1]))
    live = peak = 0
    for _, delta in events:
        live += delta
        peak = max(peak, live)
    assert peak <= 8, f'peak simultaneous background voices={peak} > 8'

    for tr in tracks:
        tr['notes'].sort(key=lambda entry: (entry['start_tick'], entry['pitch']))

    project = dict(
        format='midi-evil-project',
        version=2,
        name='RU-D2',
        tempo_bpm=120,
        beats_per_bar=4,
        beat_unit=4,
        ticks_per_quarter=TPQ,
        sample_rate=SAMPLE_RATE,
        master_gain=0.8,
        instruments=instruments,
        tracks=tracks,
    )
    (SOURCE / 'ru_d2.evil').write_text(json.dumps(project, separators=(',', ':')) + '\n')

    presets, renders = [], []
    estimated_pcm_bytes = 0
    for index, (name, program, pitched) in enumerate(specifications):
        assert len(name.encode('ascii')) <= 19, f'preset name too long: {name}'
        key_max_ticks = {}
        for tr in tracks:
            if tr['instrument'] == index:
                for entry in tr['notes']:
                    p = entry['pitch']
                    key_max_ticks[p] = max(key_max_ticks.get(p, 0), entry['duration_ticks'])
        # Shared `bones` track plays on every cue instrument at runtime.
        if index > first_cue:
            for entry in t_bones['notes']:
                p = entry['pitch']
                key_max_ticks[p] = max(key_max_ticks.get(p, 0), entry['duration_ticks'])
        zones = []
        for key in sorted(key_max_ticks):
            max_ticks = key_max_ticks[key]
            filename = f'rendered/{name}_{key}.wav'
            if pitched:
                release_seconds = 0.05
                # The backing renders no more than its longest note and release: the bank is near its limit.
                render_ticks = max_ticks + 20 if index < first_cue else max(360, max_ticks + 48)
                longest_note_seconds = round(max_ticks / 960.0 + 0.02, 4)
                estimated_pcm_bytes += int((render_ticks / 960.0 + release_seconds) * SAMPLE_RATE * 2)
            else:
                longest_note_seconds = round(max_ticks / 960.0, 4)
                release_seconds = max(0.001, round(drum_seconds[key] - longest_note_seconds - 0.002, 4))
                render_ticks = max_ticks
                estimated_pcm_bytes += int(drum_seconds[key] * SAMPLE_RATE * 2)
            renders.append(dict(instrument=index, key=key, ticks=render_ticks, wav=filename))
            zones.append(dict(
                wav=filename,
                keys=[key, key],
                root=key,
                release_seconds=release_seconds,
                longest_note_seconds=longest_note_seconds,
            ))
        if pitched:
            presets.append(dict(name=name, bank=0, program=program, zones=zones))
        else:
            presets.append(dict(name='RU-D2 drums', bank=128, program=0, zones=zones))

    save(SOURCE / 'bank.json', dict(version=1, name='RU-D2', copyright='Original AI synthesis; Be Insiculous; CC0-1.0', presets=presets))
    save(SOURCE / 'render.json', dict(
        seed=11700,
        sample_rate=SAMPLE_RATE,
        velocity=127,
        gain=0.8,
        backing_pitch_classes=sorted(backing_pcs),
        cue_pitch_classes=sorted(cue_pcs),
        renders=renders,
    ))
    print(f'RU-D2 authored: {len(renders)} zones, peak_bg_voices={peak}, est_pcm={estimated_pcm_bytes} B')


if __name__ == '__main__':
    main()
