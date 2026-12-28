#!/usr/bin/env bash
# Fails when a screen builds a design-system element by hand instead of using the shared one.
#
# The library is crates/rf-ui/src (the shared elements) and crates/rf-app/src/design (Atlas's own, once it exists).
# Everything else is a screen: a screen may call the library, never draw the element itself.
#
#   scripts/check-ds.sh            compare with scripts/ds-baseline.txt, exit 1 on a new hand-built element
#   scripts/check-ds.sh --update   accept today's state as the baseline (run after a consolidation commit)
#
# The baseline exists because the interface grew copies for two years: the guard stops the number from growing while the
# copies move into the library screen by screen, and each commit that removes one lowers the baseline.
set -uo pipefail
cd "$(dirname "$0")/.."

BASE="scripts/ds-baseline.txt"
LIB="^crates/rf-ui/src/|^crates/rf-app/src/design/"

# name<TAB>extended-regular-expression: only a hand-built element matches the expression. A pattern matches a function that
# RETURNS an element, not any function whose name looks like one: `fn progress(&self) -> &Progress` is data, not a drawn bar.
PATTERNS=$(cat <<'P'
button	\bfn button\([^;]*-> *(Stateful<Div>|Div|AnyElement|impl IntoElement|Element)
icon_button	\bfn icon_button\([^;]*-> *(Stateful<Div>|Div|AnyElement|impl IntoElement|Element)
row	\bfn (row|list_row)\([^;]*-> *(Stateful<Div>|Div|AnyElement|impl IntoElement|Element)
card	\bfn card\([^;]*-> *(Stateful<Div>|Div|AnyElement|impl IntoElement|Element)
badge	\bfn (badge|pill|chip)\([^;]*-> *(Stateful<Div>|Div|AnyElement|impl IntoElement|Element)
progress	\bfn progress\([^;]*-> *(Stateful<Div>|Div|AnyElement|impl IntoElement|Element)
context_menu	\bfn context_menu\([^;]*-> *(Stateful<Div>|Div|AnyElement|impl IntoElement|Element)
search_field	\bfn search_(box|field)\([^;]*-> *(Stateful<Div>|Div|AnyElement|impl IntoElement|Element)
tabs	\bfn tabs?\([^;]*-> *(Stateful<Div>|Div|AnyElement|impl IntoElement|Element)
switch	\bfn switch_track\(
P
)

# count <regex> -> how many builders outside the library DRAW the element themselves.
#
# A builder whose body calls the library (`crate::design::…`) is a wrapper: it names the element for its screen and hands the drawing
# to the one place that draws it, which is exactly what the guard wants. Counting it would make the number say how many names a
# screen invented, not how many copies of a drawing exist - and then the number can only be lowered by renaming, which teaches nobody
# anything. So the body is read: a signature line opens it, the first line that is a lone `}` closes it, and a body that names the
# library is not a copy.
count() {
  local re="$1" total=0 hit f ln rest verdict
  while IFS= read -r hit; do
    [ -z "$hit" ] && continue
    IFS=: read -r f ln rest <<< "$hit"
    verdict=$(awk -v s="$ln" 'NR >= s { b = b $0; if ($0 ~ /^}/) { print (b ~ /design::/) ? "lib" : "hand"; exit } }' "$f")
    [ "$verdict" = "hand" ] && total=$((total + 1))
  done < <(grep -rEn "$re" crates --include='*.rs' 2>/dev/null | grep -Ev "$LIB")
  echo "$total"
}

now=""
while IFS=$'\t' read -r name re; do
  [ -z "${name:-}" ] && continue
  now+="$name $(count "$re")"$'\n'
done <<< "$PATTERNS"

if [ "${1:-}" = "--update" ]; then
  printf '%s' "$now" > "$BASE"
  echo "check-ds: baseline written to $BASE"
  exit 0
fi

if [ ! -f "$BASE" ]; then
  echo "check-ds: $BASE is missing (run scripts/check-ds.sh --update)"
  exit 1
fi

fail=0
while read -r name n; do
  [ -z "${name:-}" ] && continue
  was=$(awk -v k="$name" '$1==k{print $2}' "$BASE")
  was=${was:-0}
  if [ "$n" -gt "$was" ]; then
    echo "check-ds: $name: $n hand-built now, $was allowed. Use the shared element from the design system."
    fail=1
  elif [ "$n" -lt "$was" ]; then
    echo "check-ds: $name: $n now, $was in the baseline - lower it with scripts/check-ds.sh --update."
  fi
done <<< "$now"

if [ "$fail" -eq 0 ]; then echo "check-ds: ok"; fi
exit "$fail"
