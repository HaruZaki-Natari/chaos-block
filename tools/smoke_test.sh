#!/usr/bin/env bash
# Installs the APK on a running emulator, launches it and fails if it does not stay alive.
set -uo pipefail
PKG=com.haru.chaosblock
mkdir -p smoke
adb install chaos-block.apk || exit 1
adb logcat -c
adb shell am start -W -n "$PKG/.MainActivity" || exit 1
sleep 25
adb exec-out screencap -p > smoke/screen.png
adb logcat -d > smoke/logcat.txt
if ! adb shell pidof "$PKG"; then
  echo "The game is not running after launch"
  grep -iE "fatal|panic|$PKG|libchaos" smoke/logcat.txt | tail -60
  exit 1
fi
echo "Smoke test passed"
