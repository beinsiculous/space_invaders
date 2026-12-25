#!/usr/bin/env python3
"""Author Midnight Toast; explicit regeneration replaces edited project/patch sources."""
import json
from pathlib import Path

SOURCE = Path(__file__).resolve().parent


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


def note(key, tick, duration=90, velocity=96):
    return dict(pitch=key, start_tick=tick, duration_ticks=duration, velocity=velocity)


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


def low_pass(cutoff_hz, envelope_amount, resonance, stages=4, key_tracking_ratio=0.6):
    return dict(
        mode='low_pass',
        cutoff_hz=cutoff_hz,
        envelope_amount=envelope_amount,
        resonance=resonance,
        stages=stages,
        key_tracking=True,
        key_tracking_ratio=key_tracking_ratio,
    )


def synth_patch(name, seed, gain, envelope, **extra):
    patch = dict(
        name=name,
        sample_rate=32000,
        seed=seed,
        gain=gain,
        duration_seconds=1.0,
        pitch_tracking=True,
        envelope=envelope,
    )
    patch.update(extra)
    return patch


def main():
    # Original NanoStudio-derived synthesis specs: keep exact MIDI programs, keys, and timings.
    patch_specs = [
        (
            'disco_bass',
            0,
            synth_patch(
                'disco_bass',
                11700,
                0.24,
                env(0.002, 0.17, 0.14),
                oscillator_mode='mix',
                oscillators=[osc('saw', 440.0, 1.0)],
                filter=low_pass(1350.0, 1.15, 0.54, stages=4, key_tracking_ratio=0.85),
                filter_envelope=env(0.002, 0.16, 0.18),
                waveshaper=dict(drive=2.4, contour=0.0, level=0.58),
            ),
        ),
        (
            'spectral_lead',
            1,
            synth_patch(
                'spectral_lead',
                11701,
                0.22,
                env(0.003, 0.22, 0.22),
                oscillator_mode='sync',
                oscillators=[osc('saw', 440.0, 0.88, detune_cents=4.0)],
                sync=dict(ratio=2.25, modulation_octaves=True, dc_block_hz=16.0),
                filter=low_pass(2100.0, 1.35, 0.38, stages=2, key_tracking_ratio=0.55),
                filter_envelope=env(0.004, 0.20, 0.28),
                lfo=dict(
                    rate_hz=6.2,
                    destination='pitch',
                    waveform='sine',
                    depth_cents=14.0,
                ),
            ),
        ),
        (
            'chord_answer',
            2,
            synth_patch(
                'chord_answer',
                11702,
                0.13,
                env(0.002, 0.13, 0.0),
                oscillator_mode='mix',
                oscillators=[
                    osc('pulse30', 440.0, 0.72, detune_cents=-5.0),
                    osc('triangle', 440.0, 0.58, detune_cents=6.0),
                ],
                filter=low_pass(2300.0, 1.1, 0.24, stages=4, key_tracking_ratio=0.5),
            ),
        ),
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

    patches_by_name = {}
    for name, program, patch in patch_specs:
        save(SOURCE / 'patches' / f'{name}.json', patch)
        patches_by_name[name] = (program, patch)

    drum_specs = {
        'midnight_kick': ('chiptune', 36, 0.68, 0.08, 0.05),
        'midnight_snare': ('chiptune', 37, 0.50, 0.07, 0.11),
        'disco_hat': ('chiptune', 40, 0.26, 0.04, 0.05),
    }

    specifications = [
        ('disco_bass', 0, True),
        ('spectral_lead', 1, True),
        ('chord_answer', 2, True),
        ('midnight_kick', 0, False),
        ('midnight_snare', 0, False),
        ('disco_hat', 0, False),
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
            kit_name, base_note, gain, _, _ = drum_specs[name]
            instruments.append(
                dict(
                    name=name,
                    source=dict(type='drum_kit', kit=kit_name, base_note=base_note),
                    midi_program=program,
                    gain=gain,
                    pan=0.0,
                )
            )

    tracks=[dict(name=name,instrument=instrument,notes=[]) for name,instrument in
            [('Nightwalk',0),('Spectre',1),('Answers',2),('Kick',3),('Snare',4),('Hat',5),
             ('bones',6),('pluck',9),('chime',8),('bonus',8),('hurt',7),('stinger',7),('jam',7)]]
    hooks=[
        [(0,72,110),(240,79,110),(720,75,220),(1200,72,110),(1560,82,240)],
        [(240,79,220),(720,75,110),(960,72,320),(1560,67,240)],
        [(0,75,110),(360,79,220),(960,82,110),(1200,79,110),(1560,75,240)],
        [(0,72,340),(720,67,110),(1080,70,220),(1560,72,360)],
        [(0,84,110),(240,82,110),(720,79,220),(1200,87,110),(1560,84,240)],
        [(240,82,220),(720,79,110),(960,75,320),(1560,79,240)],
        [(0,87,110),(360,84,220),(960,82,110),(1200,79,110),(1560,75,240)],
        [(0,82,340),(720,79,110),(1080,75,220),(1560,72,360)],
    ]
    for bar in range(32):
        start=bar*1920
        reduced=16<=bar<24
        for offset,key in [(0,36),(360,43),(720,48),(960,36),(1320,46),(1680,43)]:
            if not reduced or offset in (0,960):
                tracks[0]['notes'].append(note(key,start+offset,110,110 if offset in (0,960) else 90))
        if not reduced or bar%2==0:
            for offset,key,length in hooks[bar%4+(4 if 8<=bar<16 else 0)]:
                tracks[1]['notes'].append(note(key,start+offset,length,92 if bar>=24 else 80))
        for offset in ([1440] if reduced else [480,1440]):
            for key in ([60,63,67] if bar%2==0 else [60,67,70]):
                tracks[2]['notes'].append(note(key,start+offset,120,78))
        for offset in ([0,960] if reduced else [0,480,960,1440]):
            tracks[3]['notes'].append(note(36,start+offset,90,116))
        for offset in [480,1440]:
            tracks[4]['notes'].append(note(38,start+offset,70,108))
        for offset in range(240,1920,480 if reduced else 240):
            tracks[5]['notes'].append(note(42,start+offset,35,77 if offset%480 else 44))
        if bar%8==7:
            for offset in [1560,1680,1800]:
                tracks[4]['notes'].append(note(38,start+offset,60,85+(offset-1560)//12))
    tracks[0]['notes'].append(note(36,61320,120,112))
    for index,key in enumerate([72,79,75,82]):
        tracks[6]['notes'].append(note(key,index*240,110,118))
    # Continuous short gates let every positional shot find a note, including seams.
    for tick in range(0,61440,120):
        tracks[7]['notes'].append(note([48,55,51,58][(tick//480)%4],tick,120,54))
    tracks[8]['notes'].append(note(48,0,360,94))
    for key in [84,87,91]:
        tracks[9]['notes'].append(note(key,0,360,122))
    for key in [36,43]:
        tracks[10]['notes'].append(note(key,0,360,120))
    for key in [84,87,91,94]:
        tracks[11]['notes'].append(note(key,0,480,124))
    for index,key in enumerate([72,75,79,70]):
        tracks[12]['notes'].append(note(key,index*240,100,78))
    project=dict(format='midi-evil-project',version=2,name='Midnight Toast',tempo_bpm=144,
                 beats_per_bar=4,beat_unit=4,ticks_per_quarter=480,sample_rate=32000,
                 master_gain=0.8,instruments=instruments,tracks=tracks)
    (SOURCE/'midnight_toast.evil').write_text(json.dumps(project,separators=(',',':'))+'\n')
    presets,renders=[],[]
    for index,(name,program,pitched) in enumerate(specifications):
        keys={entry['pitch'] for track in tracks if track['instrument']==index for entry in track['notes']}
        if index in (7,8,9):
            keys.update(entry['pitch'] for entry in tracks[6]['notes'])
        zones=[]
        for key in sorted(keys):
            filename=f'rendered/{name}_{key}.wav'
            renders.append(dict(instrument=index,key=key,ticks=720,wav=filename))
            if pitched:
                longest_note_seconds = 0.42
                release_seconds = 0.05
            else:
                _, _, _, longest_note_seconds, release_seconds = drum_specs[name]
            zones.append(dict(wav=filename,keys=[key,key],root=key,
                              release_seconds=release_seconds,
                              longest_note_seconds=longest_note_seconds))
        if pitched:
            presets.append(dict(name=name,bank=0,program=program,zones=zones))
        else:
            percussion=next((preset for preset in presets if preset['bank']==128),None)
            if percussion is None:
                percussion=dict(name='Midnight drums',bank=128,program=0,zones=[])
                presets.append(percussion)
            percussion['zones'].extend(zones)
    save(SOURCE/'bank.json',dict(version=1,name='Midnight Toast',copyright='Original AI synthesis; Be Insiculous; CC0-1.0',presets=presets))
    save(SOURCE/'render.json',dict(seed=11700,sample_rate=32000,velocity=127,gain=0.8,
                                  backing_pitch_classes=[0,3,7,10],cue_pitch_classes=[0,3,7,10],renders=renders))


if __name__=='__main__':
    main()
