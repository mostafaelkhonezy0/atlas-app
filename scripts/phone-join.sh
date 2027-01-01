#!/bin/sh
# Pairs the phone the way a person does, without guessing where anything is: the screen is read with uiautomator and the
# bounds of the Connect button, the code field and Join come from that read. Usage: sh scripts/phone-join.sh <code>
set +e
CODE="$1"

dump() {
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1
  adb shell cat /sdcard/ui.xml > ui.xml 2>/dev/null
}

tap_text() {
  python3 - "$1" <<'PY'
import re, subprocess, sys
want = sys.argv[1]
try:
    xml = open('ui.xml', encoding='utf-8', errors='ignore').read()
except Exception:
    sys.exit(1)
best = None
for m in re.finditer(r'<node[^>]*/?>', xml):
    tag = m.group(0)
    if ('text="%s"' % want) not in tag:
        continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', tag)
    if not b:
        continue
    x1, y1, x2, y2 = map(int, b.groups())
    if x2 > x1 and y2 > y1:
        best = ((x1 + x2) // 2, (y1 + y2) // 2)
        break
if best is None:
    print('no node for %r' % want)
    sys.exit(1)
print('%s at %d,%d' % (want, best[0], best[1]))
subprocess.run(['adb', 'shell', 'input', 'tap', str(best[0]), str(best[1])])
PY
}

tap_class() {
  python3 - "$1" <<'PY'
import re, subprocess, sys
want = sys.argv[1]
try:
    xml = open('ui.xml', encoding='utf-8', errors='ignore').read()
except Exception:
    sys.exit(1)
for m in re.finditer(r'<node[^>]*/?>', xml):
    tag = m.group(0)
    if ('class="%s"' % want) not in tag:
        continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', tag)
    if not b:
        continue
    x1, y1, x2, y2 = map(int, b.groups())
    if x2 > x1 and y2 > y1:
        x, y = (x1 + x2) // 2, (y1 + y2) // 2
        print('%s at %d,%d' % (want, x, y))
        subprocess.run(['adb', 'shell', 'input', 'tap', str(x), str(y)])
        sys.exit(0)
print('no node for %r' % want)
sys.exit(1)
PY
}

steps() {
  python3 - "$1" <<'PY'
import re, sys
try:
    xml = open('ui.xml', encoding='utf-8', errors='ignore').read()
except Exception:
    xml = ''
seen = []
for m in re.finditer(r'(?:text|content-desc)="([^"]*)"', xml):
    t = m.group(1).strip()
    if t and t not in seen:
        seen.append(t)
with open('ui-steps.txt', 'a') as f:
    f.write('%s: %s\n' % (sys.argv[1], ' | '.join(seen)))
PY
}

front() {
  adb shell dumpsys window 2>/dev/null | grep -q "mCurrentFocus.*app.freezer" || adb shell am start -n app.freezer/.MainActivity >/dev/null 2>&1
  sleep 2
}

rm -f ui-steps.txt
front
dump
# the app opens on its front page: the shared folder's row is the way in
tap_text "Shared folder"
sleep 3
front
dump
steps "after the folder row"
# what the app said while the folder was opened: a crash leaves its trace here
adb logcat -d -t 400 | grep -E "FATAL|AndroidRuntime|app.freezer" | tail -30 > crash.txt || true
cat crash.txt || true
tap_text "Connect"
sleep 3
dump
steps "after Connect"
tap_class "android.widget.EditText"
sleep 1
# the field may hold what was there before: empty it, so the code in it is the one typed here
adb shell input keyevent 123
i=0
while [ $i -lt 70 ]; do adb shell input keyevent 67; i=$((i+1)); done
sleep 1
adb shell input text "$CODE"
sleep 2
dump
tap_text "Join"
sleep 6
steps "after Join"
adb logcat -d -t 400 | grep -E "FATAL|AndroidRuntime|app.freezer" | tail -30 > crash.txt || true
cat crash.txt || true
dump
# the window says what it matched; then it closes and the list is what is left
adb exec-out screencap -p > android-window.png
tap_text "Close"
sleep 3
front
dump
steps "after Close"
adb exec-out screencap -p > android-list.png
# and back to the front page, which now says what the folder holds
tap_text "Back"
sleep 4
dump
adb exec-out screencap -p > android-home.png
# every line of text on the screen, so the run's own log carries what the list says
python3 - <<'PY'
import re
try:
    xml = open('ui.xml', encoding='utf-8', errors='ignore').read()
except Exception:
    raise SystemExit(0)
seen = []
for m in re.finditer(r'text="([^"]*)"', xml):
    t = m.group(1).strip()
    if t and t not in seen:
        seen.append(t)
print('SCREEN TEXT: ' + ' | '.join(seen))
PY
