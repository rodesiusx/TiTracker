#!/bin/bash
# Installs the test build on the emulator, uses it, kills it, and looks again.
set -euo pipefail
id=io.github.rodesiusx.titracker
adb install -r shell/gen/android/app/build/outputs/apk/x86_64/debug/*.apk
# Shows the keyboard of the phone, even if the emulator has one of its own.
adb shell settings put secure show_ime_with_hard_keyboard 1
ANDROID=$(adb shell wm density | tail -1 | grep -oE '[0-9]+$')
export ANDROID

fail() { # says why, with what the phone logged
  echo "FAILED: $1"
  adb exec-out screencap -p > "$RUNNER_TEMP/shots/failed.png"
  adb logcat -d -t 4000 | grep -iE "titracker|ttracker|RustStdout|chromium|AndroidRuntime" | tail -60
  exit 1
}
use() { # step
  local pid=""
  until pid=$(adb shell pidof $id); do sleep 1; done
  adb forward tcp:9222 localabstract:webview_devtools_remote_"$pid"
  target/debug/probe "$1" 9222 "$RUNNER_TEMP/shots/$1" || fail "$1"
}
start() { adb shell am start -W -n $id/.MainActivity; }
picture() { sleep 2; adb exec-out screencap -p > "$RUNNER_TEMP/shots/notices/$1.png"; }
# The titles and texts that show now.
shown() { adb shell dumpsys notification --noredact | grep -A60 "NotificationRecord.*$id" | grep -E "android.(title|text)=" || true; }
appears() { # text, seconds
  for _ in $(seq "$2"); do shown | grep -q "$1" && { echo "ok   notification: $1"; return; }; sleep 1; done
  fail "no notification: $1"
}
clock() { adb shell "date $(date -u -d "$1" +%m%d%H%M%Y.%S)"; adb shell date; }

for step in first again; do
  start
  use $step
  adb shell am force-stop $id
  sleep 2
done

# Notifications with the app closed. The clock of the phone moves, so nobody waits for days.
mkdir -p "$RUNNER_TEMP/shots/notices"
adb root && adb wait-for-device
adb shell settings put global auto_time 0
adb shell setprop persist.sys.timezone UTC
start
use bill
today=$(adb shell date +%F)
adb shell input keyevent 3
sleep 3
adb shell am kill $id
sleep 2
adb shell pidof $id && fail "the app still runs"
adb shell dumpsys alarm | grep -A4 "NoticeReceiver" | head -12
# The reminder, one day before. The phone was off at nine, so it comes when the phone is back.
clock "$today +1 day 09:20"
appears "It is tomorrow" 60
adb shell cmd statusbar expand-notifications
picture reminder
adb shell cmd statusbar collapse
# A restart of the phone. Its alarm must be set again.
adb reboot
adb wait-for-device
until [ "$(adb shell getprop sys.boot_completed | tr -d '\r')" = 1 ]; do sleep 2; done
adb root && adb wait-for-device
for _ in $(seq 90); do adb shell dumpsys alarm | grep -q "NoticeReceiver" && break; sleep 1; done
adb shell dumpsys alarm | grep -q "NoticeReceiver" || fail "no alarm after the restart"
echo "ok   the alarm is back after a restart"
# The question, from the alarm itself. Android may take some minutes.
adb shell am kill $id
clock "$today +2 days 08:59:30"
appears "Did you pay it" 900
adb shell date
adb shell input keyevent 82
adb shell cmd statusbar expand-notifications
picture question
adb shell uiautomator dump /sdcard/screen.xml
spot=$(adb shell cat /sdcard/screen.xml | grep -oE '<node[^>]*Did you pay it[^>]*' | head -1 | grep -oE 'bounds="[^"]*' | grep -oE '[0-9]+' | tr '\n' ' ')
read -r a b c d <<< "$spot"
adb shell input tap $(((a + c) / 2)) $(((b + d) / 2))
use opened
shown | grep -q "Did you pay it" && fail "the notification stayed"
echo "ok   a touch opened the question, and it was paid"
