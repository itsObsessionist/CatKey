#!/bin/sh
# After installing Cat Key: the keyboard rule takes effect now, so it works right away.
modprobe uinput 2>/dev/null || true
if command -v udevadm >/dev/null 2>&1; then
  udevadm control --reload-rules 2>/dev/null || true
  udevadm trigger --subsystem-match=input --subsystem-match=misc 2>/dev/null || true
fi
exit 0
