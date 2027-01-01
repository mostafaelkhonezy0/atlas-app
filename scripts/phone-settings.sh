#!/bin/sh
# The phone's settings, driven the way a person drives them: every tap comes from the screen's own tree (uiautomator), by the
# row's text or the icon's name - never from a guessed coordinate. Appearance and language are the two settings Mohamed asked
# for (2027-01-01), and the run ends with the app back in the state it started in.
set +e

dump() {
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1
  adb shell cat /sdcard/ui.xml > ui.xml 2>/dev/null
}

# tap_name <text or content description> [last]: "last" picks the node drawn on top, which is the open window's own row
tap_name() {
  python3 - "$1" "$2" <<'PY'
import re, subprocess, sys
want, mode = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else ""
try:
    xml = open('ui.xml', encoding='utf-8', errors='ignore').read()
except Exception:
    sys.exit(1)
found = []
for m in re.finditer(r'<node[^>]*/?>', xml):
    tag = m.group(0)
    if ('text="%s"' % want) not in tag and ('content-desc="%s"' % want) not in tag:
        continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', tag)
    if not b:
        continue
    x1, y1, x2, y2 = map(int, b.groups())
    if x2 > x1 and y2 > y1:
        found.append(((x1 + x2) // 2, (y1 + y2) // 2))
if not found:
    print('no node for %r' % want)
    sys.exit(1)
x, y = found[-1] if mode == "last" else found[0]
subprocess.run(['adb', 'shell', 'input', 'tap', str(x), str(y)])
print('%s at %d,%d' % (want, x, y))
PY
}

say() {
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
}

# settings, as they ship: the two rows with what they hold now
dump
tap_name "Settings"
sleep 3
dump
adb exec-out screencap -p > android-settings.png
say

# the appearance: the desktop's four, then the light one chosen and drawn
tap_name "Appearance"
sleep 3
dump
adb exec-out screencap -p > android-theme.png
say
tap_name "Light" last
sleep 3
dump
adb exec-out screencap -p > android-light.png
say

# back to dark, so everything after this is the app as it shipped
tap_name "Appearance"
sleep 2
dump
tap_name "Dark" last
sleep 3
dump

# the language: Arabic, which builds the app again in it, then its own settings page
tap_name "Language"
sleep 2
dump
adb exec-out screencap -p > android-language.png
tap_name "العربية" last
sleep 6
dump
tap_name "الإعدادات"
sleep 3
dump
adb exec-out screencap -p > android-settings-ar.png
say

# and back to English
tap_name "اللغة"
sleep 2
dump
tap_name "English" last
sleep 6
dump
say
