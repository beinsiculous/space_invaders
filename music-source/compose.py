#!/usr/bin/env python3
"""Author RU-D2 (32-bar 120 BPM D#-minor loop) for Toast Busters.

Explicit regeneration replaces hand-edited project and patch files under music-source/.
"""
import json
from pathlib import Path

SOURCE = Path(__file__).resolve().parent
TPQ = 480
BAR = 4 * TPQ
SIXTEENTH = 120
LOOP_END = 32 * BAR
SAMPLE_RATE = 32000

# Built-in Chiptune kit pads (base_note = 36)
BD = 36
SNARE = 37
HH_CL = 38
HH_OP = 39
TOM_HI = 41
TOM_LO = 42
RIM = 43
RIDE = 44
TAMB = 45
CRASH = 46
BEEP_HI = 48
BEEP_LO = 49
CL_HI = 50
CL_LO = 51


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


def add_steps(dst, bar_idx, pad, steps, vel=112, dur=50):
    for step in steps:
        dst.append(note(pad, bar_idx * BAR + int(round(step * SIXTEENTH)), dur, vel))


def main():
    nasty_mod_lanes = [
        dict(
            rate_hz=8.0,
            beats_per_cycle=0.25,
            phase_sync='beat',
            destination='sync_ratio',
            waveform='random_step',
            sync_ratio_depth=0.80,
        ),
        dict(
            rate_hz=6.0,
            beats_per_cycle=1.0 / 3.0,
            phase_sync='beat',
            destination='sync_ratio',
            waveform='saw_down',
            sync_ratio_depth=1.95,
        ),
        dict(
            rate_hz=1.0,
            beats_per_cycle=2.0,
            phase_sync='beat',
            destination='lfo_rate',
            waveform='square',
            target_lfo=2,
            lfo_rate_depth=1.0 / 3.0,
        ),
    ]

    patch_specs = [
        (
            'intro_wah_sync',
            81,
            synth_patch(
                'intro_wah_sync',
                11700,
                0.24,
                env(0.004, 0.22, 0.40, 0.05),
                oscillator_mode='sync',
                oscillators=[osc('saw', 440.0, 0.88, detune_cents=4.0)],
                sync=dict(ratio=2.05, modulation_octaves=True, dc_block_hz=16.0),
                filter=low_pass(2200.0, 0.95, 0.28, stages=2, key_tracking_ratio=0.55),
                filter_envelope=env(0.004, 0.18, 0.30, 0.05),
                lfo=dict(
                    rate_hz=8.0,
                    beats_per_cycle=0.25,
                    phase_sync='beat',
                    destination='sync_ratio',
                    waveform='random_step',
                    sync_ratio_depth=0.45,
                ),
                delay=dict(
                    time_seconds=0.125,
                    feedback=0.18,
                    mix=0.18,
                    mode='stereo_cross',
                    right_time_ratio=0.5,
                    tail_seconds=0.12,
                ),
            ),
        ),
        (
            'nasty_bass',
            80,
            synth_patch(
                'nasty_bass',
                11701,
                0.24,
                env(0.003, 0.32, 0.70, 0.05),
                pitch_gain_per_octave=0.28,
                oscillator_mode='sync',
                oscillators=[osc('square', 440.0, 1.0, detune_cents=15.5)],
                sync=dict(ratio=1.25, modulation_octaves=True, dc_block_hz=7.5),
                filter=low_pass(1800.0, 0.0, 0.04, stages=4, key_tracking_ratio=0.65),
                lfo=dict(
                    rate_hz=10.4,
                    phase_sync='off',
                    destination='pitch',
                    waveform='sine',
                    depth_cents=5.0,
                ),
                modulation=nasty_mod_lanes,
            ),
        ),
        (
            'evil_303_sub',
            39,
            synth_patch(
                'evil_303_sub',
                11702,
                0.22,
                env(0.006, 0.32, 0.82, 0.05),
                oscillator_mode='mix',
                oscillators=[
                    osc('saw', 440.0, 0.34, detune_cents=-1189.0),
                    osc('sine', 440.0, 0.86, detune_cents=-1200.0),
                ],
                filter=low_pass(190.0, 0.35, 0.20, stages=4, key_tracking_ratio=0.80),
                filter_envelope=env(0.004, 0.22, 0.30, 0.05),
                waveshaper=dict(drive=1.6, contour=0.0, level=0.62),
            ),
        ),
        (
            'lead_303',
            82,
            synth_patch(
                'lead_303',
                11703,
                0.22,
                env(0.002, 0.25, 0.68, 0.05),
                pitch_gain_per_octave=0.35,
                oscillator_mode='mix',
                oscillators=[osc('saw', 440.0, 1.0, detune_cents=-1189.0)],
                filter=low_pass(1150.0, 0.58, 0.46, stages=4, key_tracking_ratio=0.90),
                filter_envelope=env(0.002, 0.20, 0.25, 0.05),
                waveshaper=dict(drive=2.4, contour=0.0, level=0.56),
            ),
        ),
        (
            'drop_nasty',
            83,
            synth_patch(
                'drop_nasty',
                11704,
                0.23,
                env(0.04, 0.50, 0.78, 0.05),
                pitch_gain_per_octave=0.28,
                oscillator_mode='sync',
                oscillators=[osc('square', 440.0, 1.0, detune_cents=15.5)],
                sync=dict(ratio=1.25, modulation_octaves=True, dc_block_hz=7.5),
                filter=low_pass(9500.0, 0.0, 0.02, stages=4, key_tracking_ratio=0.75),
                lfo=dict(
                    rate_hz=10.4,
                    phase_sync='off',
                    destination='pitch',
                    waveform='sine',
                    depth_cents=5.0,
                ),
                modulation=nasty_mod_lanes,
                delay=dict(
                    time_seconds=0.1875,
                    feedback=0.20,
                    mix=0.20,
                    mode='stereo_cross',
                    right_time_ratio=0.5,
                    tail_seconds=0.15,
                ),
            ),
        ),
        (
            'droid_riser',
            122,
            synth_patch(
                'droid_riser',
                11705,
                0.15,
                env(0.05, 0.40, 0.95, 0.10),
                duration_seconds=7.8,
                oscillator_mode='mix',
                oscillators=[osc('noise', 440.0, 0.95)],
                filter=low_pass(780.0, 3.6, 0.60, stages=4, key_tracking=False, key_tracking_ratio=0.0),
                filter_envelope=env(7.35, 0.20, 1.0, 0.10),
                lfo=dict(
                    rate_hz=2.0,
                    beats_per_cycle=1.0,
                    phase_sync='beat',
                    destination='amplitude',
                    waveform='saw_up',
                    amplitude_depth=0.52,
                    amplitude_transition_seconds=0.008,
                ),
                modulation=[
                    dict(
                        rate_hz=2.0,
                        beats_per_cycle=1.0,
                        phase_sync='beat',
                        destination='filter_cutoff',
                        waveform='saw_up',
                        filter_cutoff_depth=0.55,
                    ),
                ],
            ),
        ),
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

    # Exact per-pad budgets strictly below CHIP_SPECS natural durations (frames / 44100).
    chip_budgets = {
        BD: (0.08, 0.04),
        SNARE: (0.08, 0.08),
        HH_CL: (0.06, 0.05),
        HH_OP: (0.10, 0.08),
        TOM_HI: (0.07, 0.05),
        TOM_LO: (0.04, 0.03),
        RIM: (0.05, 0.04),
        RIDE: (0.09, 0.08),
        TAMB: (0.020, 0.015),
        CRASH: (0.40, 0.20),
        BEEP_HI: (0.10, 0.08),
        BEEP_LO: (0.16, 0.10),
        CL_HI: (0.025, 0.020),
        CL_LO: (0.07, 0.05),
    }

    specifications = [
        ('intro_wah_sync', 81, True),
        ('nasty_bass', 80, True),
        ('evil_303_sub', 39, True),
        ('lead_303', 82, True),
        ('drop_nasty', 83, True),
        ('droid_riser', 122, True),
        ('chiptune_drums', 0, False),
        ('glass_bones', 13, True),
        ('spectral_reed', 71, True),
        ('halo_bells', 14, True),
        ('toast_thud', 32, True),
    ]
    instruments = []
    for name, program, pitched in specifications:
        if pitched:
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='synth', patch=f'patches/{name}.json'),
                    midi_program=program,
                    gain=1.0,
                    pan=0.0,
                )
            )
        else:
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='drum_kit', kit='chiptune', base_note=36),
                    midi_program=0,
                    gain=0.45,
                    pan=0.0,
                )
            )

    tracks = [
        dict(name=name, instrument=instrument, notes=[])
        for name, instrument in [
            ('Intro Wah Sync', 0),
            ('Nasty Bass', 1),
            ('Drop 303 Sub', 2),
            ('Lead 303', 3),
            ('Drop Max Nasty', 4),
            ('Droid Riser', 5),
            ('Chiptune Drums', 6),
            ('bones', 7),
            ('pluck', 10),
            ('chime', 9),
            ('bonus', 9),
            ('hurt', 8),
            ('stinger', 8),
            ('jam', 8),
        ]
    ]
    t_wah, t_nbass, t_sub, t_l303, t_dnasty, t_riser, t_drums = tracks[:7]
    t_bones, t_pluck, t_chime, t_bonus, t_hurt, t_stinger, t_jam = tracks[7:]

    # 4-bar Intro Wah Sync motif (D#2/F2/F#2/G#2/A#2)
    wah_intro_notes = [
        note(39, 0 * SIXTEENTH, 4 * SIXTEENTH, 82),
        note(39, 4 * SIXTEENTH, 4 * SIXTEENTH, 86),
        note(39, 8 * SIXTEENTH, 4 * SIXTEENTH, 98),
        note(46, 12 * SIXTEENTH, 2 * SIXTEENTH, 124),
        note(39, 14 * SIXTEENTH, 1 * SIXTEENTH, 92),
        note(39, 15 * SIXTEENTH, 1 * SIXTEENTH, 102),
        note(42, BAR + 0 * SIXTEENTH, 3 * SIXTEENTH, 114),
        note(46, BAR + 3 * SIXTEENTH, 1 * SIXTEENTH, 112),
        note(46, BAR + 4 * SIXTEENTH, 4 * SIXTEENTH, 120),
        note(41, BAR + 8 * SIXTEENTH, 5 * SIXTEENTH, 112),
        note(41, BAR + 13 * SIXTEENTH, 2 * SIXTEENTH, 94),
        note(41, BAR + 15 * SIXTEENTH, 1 * SIXTEENTH, 92),
        note(44, 2 * BAR + 0 * SIXTEENTH, 6 * SIXTEENTH, 120),
        note(44, 2 * BAR + 6 * SIXTEENTH, 1 * SIXTEENTH, 104),
        note(44, 2 * BAR + 7 * SIXTEENTH, 5 * SIXTEENTH, 114),
        note(41, 2 * BAR + 12 * SIXTEENTH, 3 * SIXTEENTH, 112),
        note(46, 2 * BAR + 15 * SIXTEENTH, 1 * SIXTEENTH, 112),
        note(42, 3 * BAR + 0 * SIXTEENTH, 3 * SIXTEENTH, 114),
        note(42, 3 * BAR + 3 * SIXTEENTH, 2 * SIXTEENTH, 98),
        note(42, 3 * BAR + 5 * SIXTEENTH, 3 * SIXTEENTH, 108),
        note(41, 3 * BAR + 8 * SIXTEENTH, 1 * SIXTEENTH, 104),
        note(41, 3 * BAR + 9 * SIXTEENTH, 6 * SIXTEENTH, 112),
        note(41, 3 * BAR + 15 * SIXTEENTH, 1 * SIXTEENTH, 98),
    ]
    # Octave-up Wah Sync break (bars 17-20) and build 2 (bars 21-24), snapped cleanly to D# minor.
    wah_break_build2_notes = [
        # Bar 17 (relative 0)
        note(54, 0, 240, 114), note(53, 240, 120, 96), note(46, 360, 120, 100),
        note(51, 480, 360, 104), note(53, 840, 120, 114), note(51, 960, 240, 118),
        note(63, 1200, 120, 120), note(58, 1320, 120, 106), note(51, 1440, 120, 104), note(58, 1560, 360, 100),
        # Bar 18
        note(51, BAR + 0, 480, 108), note(63, BAR + 480, 120, 96), note(51, BAR + 600, 360, 98),
        note(49, BAR + 960, 120, 112), note(58, BAR + 1080, 120, 102), note(51, BAR + 1200, 240, 110),
        note(49, BAR + 1440, 360, 116), note(56, BAR + 1800, 120, 122),
        # Bar 19
        note(56, 2 * BAR + 0, 360, 120), note(46, 2 * BAR + 360, 240, 120), note(51, 2 * BAR + 600, 240, 114),
        note(46, 2 * BAR + 840, 120, 114), note(51, 2 * BAR + 960, 360, 112), note(63, 2 * BAR + 1320, 120, 102),
        note(51, 2 * BAR + 1440, 360, 112), note(58, 2 * BAR + 1800, 120, 98),
        # Bar 20
        note(51, 3 * BAR + 0, 240, 104), note(58, 3 * BAR + 240, 240, 108), note(51, 3 * BAR + 480, 360, 114),
        note(58, 3 * BAR + 840, 120, 100), note(51, 3 * BAR + 960, 240, 106), note(58, 3 * BAR + 1200, 120, 102),
        note(56, 3 * BAR + 1320, 120, 94), note(49, 3 * BAR + 1440, 120, 102), note(56, 3 * BAR + 1560, 120, 114),
        note(49, 3 * BAR + 1680, 120, 110), note(54, 3 * BAR + 1800, 120, 112),
        # Bar 21 (Build 2)
        note(49, 4 * BAR + 0, 240, 104), note(48, 4 * BAR + 240, 240, 114), note(51, 4 * BAR + 480, 120, 104),
        note(58, 4 * BAR + 600, 120, 106), note(46, 4 * BAR + 720, 120, 124), note(48, 4 * BAR + 840, 120, 98),
        note(58, 4 * BAR + 960, 240, 118), note(46, 4 * BAR + 1200, 120, 114), note(58, 4 * BAR + 1320, 120, 100),
        note(51, 4 * BAR + 1440, 120, 120), note(58, 4 * BAR + 1560, 120, 112), note(51, 4 * BAR + 1680, 240, 104),
        # Bar 22
        note(51, 5 * BAR + 0, 480, 104), note(51, 5 * BAR + 480, 480, 118), note(49, 5 * BAR + 960, 360, 122),
        note(56, 5 * BAR + 1320, 120, 108), note(49, 5 * BAR + 1440, 120, 122), note(54, 5 * BAR + 1560, 120, 116),
        note(56, 5 * BAR + 1680, 240, 116),
        # Bar 23
        note(51, 6 * BAR + 0, 240, 114), note(56, 6 * BAR + 240, 240, 116), note(51, 6 * BAR + 480, 240, 112),
        note(58, 6 * BAR + 720, 120, 116), note(56, 6 * BAR + 840, 120, 108), note(51, 6 * BAR + 960, 240, 106),
        note(58, 6 * BAR + 1200, 480, 110), note(46, 6 * BAR + 1680, 120, 100), note(58, 6 * BAR + 1800, 120, 104),
        # Bar 24
        note(51, 7 * BAR + 0, 360, 104), note(58, 7 * BAR + 360, 360, 112), note(51, 7 * BAR + 720, 240, 114),
        note(49, 7 * BAR + 960, 240, 118), note(53, 7 * BAR + 1200, 120, 110), note(56, 7 * BAR + 1320, 120, 104),
        note(54, 7 * BAR + 1440, 120, 106), note(49, 7 * BAR + 1560, 120, 114), note(46, 7 * BAR + 1680, 120, 116),
        note(54, 7 * BAR + 1800, 120, 110),
    ]

    # Nasty Bass 4-bar line: D#2->A#2 | F#2->F2 | G#2->F2 | F#2->F2
    nasty_bass_4bar = [
        (39, 0, 12 * SIXTEENTH, 116),
        (46, 12 * SIXTEENTH, 4 * SIXTEENTH, 120),
        (42, BAR + 0, 8 * SIXTEENTH, 114),
        (41, BAR + 8 * SIXTEENTH, 8 * SIXTEENTH, 116),
        (44, 2 * BAR + 0, 12 * SIXTEENTH, 116),
        (41, 2 * BAR + 12 * SIXTEENTH, 4 * SIXTEENTH, 116),
        (42, 3 * BAR + 0, 8 * SIXTEENTH, 114),
        (41, 3 * BAR + 8 * SIXTEENTH, 8 * SIXTEENTH, 116),
    ]

    # Lead 303 Pattern A (+12 MIDI for -1189c detune)
    lead_303_a = [
        (63, 0, 8 * SIXTEENTH, 116), (75, 8 * SIXTEENTH, 4 * SIXTEENTH, 108), (58, 12 * SIXTEENTH, 4 * SIXTEENTH, 120),
        (66, BAR + 0, 4 * SIXTEENTH, 112), (73, BAR + 4 * SIXTEENTH, 4 * SIXTEENTH, 110),
        (65, BAR + 8 * SIXTEENTH, 4 * SIXTEENTH, 114), (72, BAR + 12 * SIXTEENTH, 4 * SIXTEENTH, 110),
        (68, 2 * BAR + 0, 4 * SIXTEENTH, 116), (75, 2 * BAR + 4 * SIXTEENTH, 8 * SIXTEENTH, 112),
        (65, 2 * BAR + 12 * SIXTEENTH, 4 * SIXTEENTH, 114),
        (66, 3 * BAR + 0, 4 * SIXTEENTH, 112), (73, 3 * BAR + 4 * SIXTEENTH, 4 * SIXTEENTH, 114),
        (65, 3 * BAR + 8 * SIXTEENTH, 4 * SIXTEENTH, 114), (72, 3 * BAR + 12 * SIXTEENTH, 4 * SIXTEENTH, 112),
    ]
    # Lead 303 Pattern B acid chatter (+12 MIDI for -1189c detune)
    lead_303_b = [
        (63, 0, 2 * SIXTEENTH, 120), (58, 2 * SIXTEENTH, 2 * SIXTEENTH, 110),
        (63, 4 * SIXTEENTH, 3 * SIXTEENTH, 114), (70, 7 * SIXTEENTH, 1 * SIXTEENTH, 116),
        (63, 8 * SIXTEENTH, 2 * SIXTEENTH, 114), (70, 10 * SIXTEENTH, 2 * SIXTEENTH, 118),
        (58, 12 * SIXTEENTH, 2 * SIXTEENTH, 108), (63, 14 * SIXTEENTH, 2 * SIXTEENTH, 116),
        (70, BAR + 0, 4 * SIXTEENTH, 118), (70, BAR + 4 * SIXTEENTH, 3 * SIXTEENTH, 112),
        (63, BAR + 7 * SIXTEENTH, 1 * SIXTEENTH, 110), (61, BAR + 8 * SIXTEENTH, 4 * SIXTEENTH, 116),
        (68, BAR + 12 * SIXTEENTH, 2 * SIXTEENTH, 114), (61, BAR + 14 * SIXTEENTH, 2 * SIXTEENTH, 114),
        (63, 2 * BAR + 0, 2 * SIXTEENTH, 118), (70, 2 * BAR + 2 * SIXTEENTH, 2 * SIXTEENTH, 112),
        (68, 2 * BAR + 4 * SIXTEENTH, 2 * SIXTEENTH, 114), (63, 2 * BAR + 6 * SIXTEENTH, 2 * SIXTEENTH, 112),
        (70, 2 * BAR + 8 * SIXTEENTH, 2 * SIXTEENTH, 116), (63, 2 * BAR + 10 * SIXTEENTH, 2 * SIXTEENTH, 112),
        (70, 2 * BAR + 12 * SIXTEENTH, 2 * SIXTEENTH, 114), (58, 2 * BAR + 14 * SIXTEENTH, 2 * SIXTEENTH, 110),
        (70, 3 * BAR + 0, 3 * SIXTEENTH, 116), (63, 3 * BAR + 3 * SIXTEENTH, 1 * SIXTEENTH, 112),
        (70, 3 * BAR + 4 * SIXTEENTH, 3 * SIXTEENTH, 114), (58, 3 * BAR + 7 * SIXTEENTH, 1 * SIXTEENTH, 110),
        (61, 3 * BAR + 8 * SIXTEENTH, 2 * SIXTEENTH, 112), (63, 3 * BAR + 10 * SIXTEENTH, 2 * SIXTEENTH, 114),
        (68, 3 * BAR + 12 * SIXTEENTH, 1 * SIXTEENTH, 116), (66, 3 * BAR + 13 * SIXTEENTH, 1 * SIXTEENTH, 114),
        (65, 3 * BAR + 14 * SIXTEENTH, 2 * SIXTEENTH, 118),
    ]

    # Bars 1-4 (0..3): Intro Wah Sync + SnareIn/HatsIn
    t_wah['notes'].extend(wah_intro_notes)
    add_steps(t_drums['notes'], 0, BD, [0, 10], 116, 55)
    add_steps(t_drums['notes'], 0, SNARE, [4, 12], 116, 55)
    add_steps(t_drums['notes'], 0, TOM_LO, [14.5], 90, 30)
    add_steps(t_drums['notes'], 1, BD, [0, 10, 11], 116, 55)
    add_steps(t_drums['notes'], 1, SNARE, [4, 12], 116, 55)
    for b in (2, 3):
        add_steps(t_drums['notes'], b, BD, [0, 10], 116, 55)
        add_steps(t_drums['notes'], b, SNARE, [4, 12], 116, 55)
        add_steps(t_drums['notes'], b, HH_OP, [4, 12], 108, 70)
        add_steps(t_drums['notes'], b, HH_CL, [2, 3, 9, 10, 11], 102, 45)

    # Bars 5-12 (4..11): Main (Nasty Bass + Sub reinforcement + Lead 303 A/B)
    for repeat_bar in (4, 8):
        base = repeat_bar * BAR
        for pitch, off, dur, vel in nasty_bass_4bar:
            t_nbass['notes'].append(note(pitch, base + off, dur, vel))
            # Same MIDI keys {39,41,42,44,46} keep the soundfont bank compact while -1200c sounds D#1..A#1
            t_sub['notes'].append(note(pitch, base + off, dur, 86))
    for pitch, off, dur, vel in lead_303_a:
        t_l303['notes'].append(note(pitch, 4 * BAR + off, dur, vel))
    for pitch, off, dur, vel in lead_303_b:
        t_l303['notes'].append(note(pitch, 8 * BAR + off, dur, vel))
    for b in range(4, 12):
        add_steps(t_drums['notes'], b, BD, [0, 2, 6, 10], 116, 55)
        add_steps(t_drums['notes'], b, SNARE, [4, 12], 116, 55)
        add_steps(t_drums['notes'], b, HH_OP, [4, 12], 110, 70)
        add_steps(t_drums['notes'], b, HH_CL, [1, 3, 8, 9, 11], 104, 45)
        add_steps(t_drums['notes'], b, TOM_HI, [6], 106, 50)
        add_steps(t_drums['notes'], b, CL_HI, [7], 102, 20)
        add_steps(t_drums['notes'], b, TAMB, [1.5, 2.5, 15.5], 92, 18)
    add_steps(t_drums['notes'], 4, CRASH, [0], 108, 360)

    # Bars 13-16 (12..15): Solo 303 Break (Nasty Bass drops out)
    for pitch, off, dur, vel in lead_303_b:
        t_l303['notes'].append(note(pitch, 12 * BAR + off, dur, vel))
    for b in range(12, 16):
        add_steps(t_drums['notes'], b, BD, [0, 2, 6, 10], 116, 55)
        add_steps(t_drums['notes'], b, SNARE, [4, 12], 116, 55)
        add_steps(t_drums['notes'], b, HH_OP, [4, 12], 110, 70)
        add_steps(t_drums['notes'], b, HH_CL, [1, 3, 8, 9, 11], 104, 45)
        add_steps(t_drums['notes'], b, CRASH, [6], 106, 360)
    add_steps(t_drums['notes'], 12, BEEP_HI, [14], 104, 70)
    add_steps(t_drums['notes'], 13, RIM, [15], 106, 40)

    # Bars 17-24 (16..23): Octave-up Wah Sync Break (17-20) + Build 2 & Droid Riser (21-24)
    for entry in wah_break_build2_notes:
        t_wah['notes'].append(note(entry['pitch'], 16 * BAR + entry['start_tick'], entry['duration_ticks'], entry['velocity']))
    for b in range(16, 20):
        rel = b - 16
        add_steps(t_drums['notes'], b, BD, [0, 2, 6, 8, 10] if rel != 0 else [0, 2, 6, 8, 11], 116, 55)
        add_steps(t_drums['notes'], b, SNARE, [4, 12], 114, 55)
        add_steps(t_drums['notes'], b, HH_OP, [4, 12], 112, 70)
        add_steps(t_drums['notes'], b, HH_CL, [3, 9, 11], 104, 45)
        add_steps(t_drums['notes'], b, CRASH, [0], 108, 360)
        add_steps(t_drums['notes'], b, TOM_HI, [6], 108, 50)
        add_steps(t_drums['notes'], b, CL_HI, [7] if rel % 2 == 1 else [6], 108, 20)
        add_steps(t_drums['notes'], b, TAMB, [0.5, 1.5, 2.5, 7.0, 7.5], 96, 18)
        add_steps(t_drums['notes'], b, RIDE, [1.5, 2.0, 2.5], 92, 70)
    add_steps(t_drums['notes'], 16, BEEP_HI, [14], 112, 70)
    add_steps(t_drums['notes'], 16, BEEP_LO, [12], 106, 110)
    add_steps(t_drums['notes'], 18, BEEP_HI, [14], 110, 70)
    add_steps(t_drums['notes'], 18, BEEP_LO, [12], 106, 110)
    add_steps(t_drums['notes'], 19, BEEP_LO, [14], 104, 110)
    add_steps(t_drums['notes'], 17, RIM, [14], 104, 40)

    # Bars 21-24: Droid Riser on key 63 (D#4, pitch_tracking=True / filter.key_tracking=False)
    t_riser['notes'].append(note(63, 20 * BAR + 360, 7320, 122))
    cl_lo_bars = [
        [0, 2, 6, 12, 14],
        [0, 2, 6, 8, 12],
        [0, 2, 8, 10, 12],
        [0, 2, 6, 10],
    ]
    cl_hi_bars = [
        [8, 10],
        [6, 10, 14],
        [6, 14],
        [2, 8, 14],
    ]
    for rel in range(4):
        b = 20 + rel
        add_steps(t_drums['notes'], b, BD, [0, 2, 6, 8, 10] + ([11] if rel == 1 else []), 114, 55)
        add_steps(t_drums['notes'], b, SNARE, [4, 12], 116, 55)
        add_steps(t_drums['notes'], b, HH_OP, [4, 12], 110, 70)
        add_steps(t_drums['notes'], b, HH_CL, [3, 9], 100, 45)
        add_steps(t_drums['notes'], b, CL_LO, cl_lo_bars[rel], 114, 55)
        add_steps(t_drums['notes'], b, CL_HI, cl_hi_bars[rel], 112, 20)
    add_steps(t_drums['notes'], 23, SNARE, [13, 14, 15], 108, 55)

    # Bars 25-32 (24..31): The Drop Switch (Evil-303 sub + screaming Drop Max Nasty lead)
    drop_roots = [
        (27, 0 * BAR, BAR, 124),
        (34, 1 * BAR, BAR, 124),
        (29, 2 * BAR, BAR, 122),
        (32, 3 * BAR, 960, 122),
        (30, 3 * BAR + 960, 480, 120),
        (29, 3 * BAR + 1440, 480, 118),
        (27, 4 * BAR, BAR, 124),
        (34, 5 * BAR, BAR, 124),
        (30, 6 * BAR, BAR, 122),
        (32, 7 * BAR, 960, 122),
        (30, 7 * BAR + 960, 480, 120),
        (29, 7 * BAR + 1440, 480, 120),
    ]
    for p, off, dur, vel in drop_roots:
        t_sub['notes'].append(note(p + 12, 24 * BAR + off, dur, vel))
        t_dnasty['notes'].append(note(p + 24, 24 * BAR + off, dur, vel))
    for b in range(24, 32):
        add_steps(t_drums['notes'], b, BD, [0, 2, 6, 10], 120, 55)
        add_steps(t_drums['notes'], b, SNARE, [4, 12], 120, 55)
        add_steps(t_drums['notes'], b, HH_OP, [4, 12], 112, 70)
        add_steps(t_drums['notes'], b, HH_CL, [1, 3, 8, 9, 11], 106, 45)
        add_steps(t_drums['notes'], b, TOM_HI, [6], 108, 50)
        add_steps(t_drums['notes'], b, CL_HI, [7], 104, 20)
        add_steps(t_drums['notes'], b, TAMB, [1.5, 2.5, 15.5], 94, 18)
    add_steps(t_drums['notes'], 24, CRASH, [0], 114, 360)
    add_steps(t_drums['notes'], 28, CRASH, [0], 114, 360)
    add_steps(t_drums['notes'], 31, BEEP_HI, [14], 112, 70)
    add_steps(t_drums['notes'], 31, BEEP_LO, [12], 108, 110)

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
    backing_tracks = tracks[:7]
    cue_tracks = tracks[7:]
    backing_pcs = {entry['pitch'] % 12 for tr in backing_tracks if tr['instrument'] != 6 for entry in tr['notes']}
    cue_pcs = {entry['pitch'] % 12 for tr in cue_tracks for entry in tr['notes']}
    assert backing_pcs == {0, 1, 3, 5, 6, 8, 10}, f'unexpected backing_pcs: {sorted(backing_pcs)}'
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
    assert peak <= 7, f'peak simultaneous background voices={peak} > 7'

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
        # Shared `bones` track plays on instruments 7, 8, 9, and 10 at runtime.
        if index in (8, 9, 10):
            for entry in t_bones['notes']:
                p = entry['pitch']
                key_max_ticks[p] = max(key_max_ticks.get(p, 0), entry['duration_ticks'])
        zones = []
        for key in sorted(key_max_ticks):
            max_ticks = key_max_ticks[key]
            filename = f'rendered/{name}_{key}.wav'
            if pitched:
                release_seconds = 0.10 if name == 'droid_riser' else 0.05
                render_ticks = max(360, max_ticks + 48)
                longest_note_seconds = round(max_ticks / 960.0 + 0.02, 4)
                estimated_pcm_bytes += int((render_ticks / 960.0 + release_seconds) * SAMPLE_RATE * 2)
            else:
                longest_note_seconds, release_seconds = chip_budgets[key]
                render_ticks = max(120, max_ticks + 24)
                estimated_pcm_bytes += int((longest_note_seconds + release_seconds + 0.04) * SAMPLE_RATE * 2)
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
