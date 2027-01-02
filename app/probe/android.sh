#!/bin/bash
# Installs the test build on the emulator, uses it, kills it, and looks again.
set -euo pipefail
id=io.github.rodesiusx.titracker
adb install -r shell/gen/android/app/build/outputs/apk/x86_64/debug/*.apk
# Shows the keyboard of the phone, even if the emulator has one of its own.
adb shell settings put secure show_ime_with_hard_keyboard 1
ANDROID=$(adb shell wm density | tail -1 | grep -oE '[0-9]+$')
export ANDROID
for step in first again; do
  adb shell am start -W -n $id/.MainActivity
  pid=""
  until pid=$(adb shell pidof $id); do sleep 1; done
  adb forward tcp:9222 localabstract:webview_devtools_remote_"$pid"
  if ! target/debug/probe $step 9222 "$RUNNER_TEMP/shots/$step"; then
    adb exec-out screencap -p > "$RUNNER_TEMP/shots/$step/screen.png"
    adb logcat -d -t 4000 | grep -iE "titracker|ttracker|RustStdout|chromium|AndroidRuntime" | tail -60
    exit 1
  fi
  adb shell am force-stop $id
  sleep 2
done
