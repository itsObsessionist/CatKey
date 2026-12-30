#!/usr/bin/env python3
"""The build's Linux check only: a pretend keyboard (through /dev/uinput) that, after a wait, presses
the Super key on its own and then Escape. Cat Key takes keyboards as they come, so the build can see
its whole keyboard path work on Linux: the keyboard taken, the Super key held back, Cat Spot opened."""
import sys
import time

from evdev import UInput, ecodes as e

wait = float(sys.argv[1]) if len(sys.argv) > 1 else 20.0
ui = UInput({e.EV_KEY: list(range(1, 249))}, name="CI keyboard")
print("pretend keyboard ready:", ui.device.path, flush=True)
time.sleep(wait)


def tap(code):
    ui.write(e.EV_KEY, code, 1)
    ui.syn()
    time.sleep(0.08)
    ui.write(e.EV_KEY, code, 0)
    ui.syn()


tap(e.KEY_LEFTMETA)
print("pressed the Super key", flush=True)
time.sleep(3)
tap(e.KEY_ESC)
time.sleep(2)
ui.close()
