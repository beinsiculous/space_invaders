#!/usr/bin/env python3
"""Stage RU-D2 using the shared MIDI Evil build pipeline."""
from pathlib import Path
import subprocess
import sys

source = Path(__file__).resolve().parent
subprocess.run(['python3', str(source.parents[2]/'insiculous_2d/scripts/build_music.py'),
                str(source/'ru_d2.evil'), 'ai_toast_busters', *sys.argv[1:]], check=True)
