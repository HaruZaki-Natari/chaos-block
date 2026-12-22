#!/usr/bin/env bash
# Installs the APK on a running emulator, launches it and fails if it does not stay alive.
set -uo pipefail
PKG=com.haru.chaosblock
mkdir -p smoke
adb install chaos-block.apk || exit 1
adb logcat -c
AAPT="$(ls -d "$ANDROID_HOME"/build-tools/* | tail -1)/aapt"
"$AAPT" dump badging chaos-block.apk | head -20
unzip -l chaos-block.apk
adb shell pm list packages | grep -i haru
adb shell cmd package resolve-activity --brief -c android.intent.category.LAUNCHER "$PKG"
adb shell am start -W -n "$PKG/.MainActivity" || exit 1
sleep 25
# แตะ CHARACTER CREATOR เพื่อให้ภาพ README โชว์สไปรต์ตัวละครใหม่ (พลาดเป็น PLAY ก็ยังเห็นโลกใหม่)
adb shell input tap 160 348 || true
sleep 4
adb exec-out screencap -p > smoke/screen.png
adb logcat -d > smoke/logcat.txt
if ! adb shell pidof "$PKG"; then
  echo "The game is not running after launch"
  grep -iE "fatal|panic|$PKG|libchaos" smoke/logcat.txt | tail -60
  exit 1
fi
echo "Smoke test passed"
