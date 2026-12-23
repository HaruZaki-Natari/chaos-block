#!/usr/bin/env bash
# render_smoke.sh — emulator render check (v1.0.1+)
# NOTE: android-emulator-runner parseScript() ตัด script เป็น "บรรทัดละ sh -c"
#       จึงต้องเรียกเป็นบรรทัดเดียวจาก workflow: script: bash tools/render_smoke.sh
set -e
echo "::notice::smoke stage=begin"
python3 -c "import PIL" 2>/dev/null || pip install --quiet pillow
adb install -r build/chaos-block.apk || { echo "::error::smoke: install failed"; exit 1; }
echo "::notice::smoke stage=installed"
# Godot manifest ใช้ relative .GodotApp / .GodotAppLauncher — resolve จริงจาก launcher intent (ห้ามเดา)
PKG=com.haruzaki.chaosblock
COMP=$(adb shell cmd package resolve-activity --brief -c android.intent.category.LAUNCHER "$PKG" 2>/dev/null | tail -n 1 | tr -d '\r')
echo "::notice::smoke launcher=$COMP"
case "$COMP" in
  "$PKG"/*) ;;
  *) echo "::error::smoke: cannot resolve launcher activity for $PKG (got: $COMP)"; exit 1 ;;
esac
AMOUT=$(adb shell am start -W -n "$COMP" 2>&1) || { echo "::error::smoke: am start failed: $AMOUT"; exit 1; }
echo "::notice::smoke amstart=$(echo "$AMOUT" | tr '\n' '~' | head -c 300)"
sleep 8
mkdir -p smoke
for i in 1 2 3 4 5 6; do
  sleep 20
  echo "::notice::smoke focus$i=$(adb shell dumpsys window 2>/dev/null | grep -E 'mCurrentFocus|mFocusedApp' | tr '\n' ' ' | head -c 260)"
  echo "::notice::smoke resumed$i=$(adb shell dumpsys activity activities 2>/dev/null | grep -oE 'ResumedActivity[^\"]*' | head -1 | head -c 260)"
  rc=9
  if timeout 15 adb exec-out screencap -p > smoke/godot.png; then
    echo "::notice::smoke stage=shot$i bytes=$(wc -c < smoke/godot.png)"
    rc=0
    python3 tools/render_smoke_check.py smoke/godot.png || rc=$?
  else
    echo "::error::smoke: screencap failed or timeout"
    exit 1
  fi
  if [ "$rc" = "2" ] && [ "$i" = "1" ]; then
    echo "::notice::smoke pidof=$(adb shell pidof com.haruzaki.chaosblock 2>&1 | tr -d '\r' | head -c 60)"
    echo "::error::smoke logcat=$(adb logcat -d 2>/dev/null | grep -iE 'godot|SCRIPT ERROR|chaosblock|FATAL|Fatal signal' | tail -n 50 | tr '\n' '~' | head -c 2400)"
  fi
  echo "::notice::smoke stage=check$i rc=$rc"
  if [ "$rc" = "0" ]; then echo "::notice::smoke stage=PASS"; exit 0; fi
  if [ "$rc" = "1" ]; then echo "::error::smoke: fatal check failed"; exit 1; fi
done
echo "::error::smoke: screen still blank after 4 tries (v1.0-style regression)"
exit 1
