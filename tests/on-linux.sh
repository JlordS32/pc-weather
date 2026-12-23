#!/usr/bin/env bash
set -u
app=$(realpath "$1")
shots=${2:-shots}
mkdir -p "$shots"
workplace=$(mktemp -d)
export DISPLAY=:78 XDG_CONFIG_HOME="$workplace" XDG_SESSION_TYPE=x11
started=()
failures=()
running=

fail() { failures+=("$1"); }
picture() { import -window root "$shots/$1.png"; }
overlay() { xdotool search --onlyvisible --class PcWeather 2>/dev/null | head -1; }
changed() { compare -metric AE "$1" "$2" null: 2>&1 | sed 's/ .*//'; }
finish() {
  kill "${started[@]}" "$running" 2>/dev/null
  rm -rf "$workplace"
}
trap finish EXIT

Xvfb :78 -screen 0 1920x1080x24 >/dev/null 2>&1 & started+=($!)
sleep 2
openbox >/dev/null 2>&1 & started+=($!)
xsetroot -solid '#5b86a8'
sleep 1

"$app" storm 2>"$workplace/said" & running=$!
sleep 3
[ -z "$(overlay)" ] || fail "weather showed without a compositor"
grep -q compositor "$workplace/said" || fail "nothing was said about the missing compositor"
picom --backend xrender --no-fading-openclose >/dev/null 2>&1 & started+=($!)
sleep 4
[ -n "$(overlay)" ] || fail "weather did not come when the compositor started"
"$app" quit
wait $running || fail "quit did not work"

xterm -bg white -fg black -geometry 90x24+250+300 & started+=($!)
xterm -bg black -fg white -geometry 90x24+1000+500 & started+=($!)
sleep 3
picture empty

for weather in sun wind fog rain storm snow; do
  "$app" $weather & running=$!
  sleep 7
  ours=$(overlay)
  before=$(awk '{print $14 + $15}' /proc/$running/stat)
  caught=0 hidden=0
  for spot in {1..30}; do
    xdotool mousemove $((RANDOM % 1900 + 5)) $((RANDOM % 1000 + 40))
    under=$(xdotool getmouselocation --shell | sed -n 's/WINDOW=//p')
    [ "$under" = "$ours" ] && caught=$((caught + 1))
    [ -n "$(overlay)" ] || hidden=$((hidden + 1))
    sleep 0.1
  done
  sleep 2
  after=$(awk '{print $14 + $15}' /proc/$running/stat)
  memory=$(awk '/VmRSS/ {print int($2 / 1024)}' /proc/$running/status)
  picture $weather
  drawn=$(changed "$shots/empty.png" "$shots/$weather.png")
  echo "$weather: hidden $hidden/30, clicks caught $caught/30, $((after - before)) ticks in about 6 s, $memory MB, $drawn pixels changed"
  [ $hidden = 0 ] || fail "$weather blinked"
  [ $caught = 0 ] || fail "$weather caught clicks"
  [ "${drawn%.*}" -gt 1000 ] || fail "$weather drew nothing"
  "$app" quit
  wait $running || fail "quit did not work"
done

"$app" snow & running=$!
sleep ${PILE_SECONDS:-40}
picture pile
window=$(xdotool search --class xterm | tail -1)
for step in {1..12}; do xdotool windowmove "$window" $((1000 - step * 12)) 520; sleep 0.05; done
sleep 0.3
picture shaken
wmctrl -i -a "$window"
sleep 0.5
wmctrl -r :ACTIVE: -b add,fullscreen
sleep 2.5
[ -z "$(overlay)" ] || fail "weather stayed over a fullscreen app"
wmctrl -i -a "$(xdotool search --class xterm | head -1)"
sleep 2.5
[ -z "$(overlay)" ] || fail "weather came back over a fullscreen app without focus"
wmctrl -i -a "$window"
sleep 0.5
wmctrl -r :ACTIVE: -b remove,fullscreen
sleep 2.5
[ -n "$(overlay)" ] || fail "weather did not come back after a fullscreen app"
i3lock --nofork --color 203040 & locker=$!
sleep 2.5
[ -z "$(overlay)" ] || fail "weather showed over the lock screen"
kill $locker
sleep 2.5
[ -n "$(overlay)" ] || fail "weather did not come back after unlocking"
"$app" pause
sleep 1.5
[ -z "$(overlay)" ] || fail "pause did not hide the weather"
"$app" fog
sleep 1.5
[ -n "$(overlay)" ] || fail "a second copy did not pass its word on"
"$app" auto
sleep 5
burners=()
for core in $(seq "$(nproc)"); do timeout 50 sh -c 'while :; do :; done' & burners+=($!); done
dark=0
for look in {1..14}; do
  sleep 3
  picture real-storm
  dark=$(convert "$shots/real-storm.png" -crop 1920x1+0+12 +repage -fx '(r<0.45 && b>r) ? 1 : 0' -format '%[fx:int(100*mean)]' info:)
  [ "$dark" -ge 60 ] && break
done
kill "${burners[@]}" 2>/dev/null
"$app" quit
wait $running || fail "quit did not work"
echo "A busy processor turned $dark% of the top edge into storm cloud"
[ "$dark" -ge 60 ] || fail "a busy processor did not bring a storm"
grep -q "has_seen_tour" "$XDG_CONFIG_HOME/pc-weather/settings.txt" || fail "settings were not kept"

if [ ${#failures[@]} -gt 0 ]; then
  printf '%s\n' "${failures[@]}"
  exit 1
fi
echo "All good"
