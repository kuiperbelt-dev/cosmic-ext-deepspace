#!/bin/bash
# Window check: from the start page, Home is scanned and shown, at four window widths.
#   tools/start-check.sh PROGRAM [PICTURES-FOLDER]
# Runs in a virtual desktop of its own (vdesk) and a sandbox (bwrap) whose home is a made-up folder, so it reads no
# real files. Exits 1 when the program ends or does not scan.
set -euo pipefail
unset WAYLAND_DISPLAY DISPLAY DBUS_SESSION_BUS_ADDRESS
now() { date +%H:%M:%S.%3N; }
die() { echo "$(now) FAIL: $*" >&2; exit 1; }
prog=$(realpath "${1:?usage: tools/start-check.sh PROGRAM [PICTURES-FOLDER]}")
[ -x "$prog" ] || die "no program at $prog"
for need in vdesk bwrap wtype; do command -v $need >/dev/null || die "$need is not installed"; done
work=$(mktemp -d); pics=${2:-$work}; mkdir -p "$pics"
export VDESK_NAME=${VDESK_NAME:-deepspace-start}-check
pid=
end() { [ -z "$pid" ] || { kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; }; pid=; }
trap 'end; vdesk stop >/dev/null 2>&1 || true; rm -rf "$work"' EXIT
vdesk start 1600x780 >/dev/null
run=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
socket=$run/$(sed -n 's/^WAYLAND_DISPLAY=//p' "$run/vdesk-$VDESK_NAME/env")
bus=$(sed -n 's/^DBUS_SESSION_BUS_ADDRESS=unix:path=\([^,]*\).*/\1/p' "$run/vdesk-$VDESK_NAME/env")
press() { vdesk sh wtype "$@"; sleep 0.3; }

for width in 460 900 1100 1600; do
  home=$work/home-$width; log=$work/$width.log
  mkdir -p "$home/Pictures" "$home/Music"
  head -c 3000000 /dev/zero >"$home/Pictures/lake.raw"; head -c 1000000 /dev/zero >"$home/Music/tune.wav"
  vdesk sh swaymsg output HEADLESS-1 resolution "${width}x780" >/dev/null
  bwrap --ro-bind /usr /usr --ro-bind /etc /etc --symlink usr/lib /lib --symlink usr/lib64 /lib64 --symlink usr/bin /bin \
    --proc /proc --dev /dev --tmpfs /tmp --perms 0700 --dir /run/user/1000 --ro-bind "$prog" /tmp/deepspace \
    --bind "$socket" /run/user/1000/wayland-9 --bind "$bus" /run/user/1000/bus --bind "$home" /home/alex \
    --unshare-pid --unshare-net --die-with-parent --clearenv --chdir /home/alex \
    --setenv HOME /home/alex --setenv PATH /usr/bin --setenv LANG C.UTF-8 --setenv RUST_BACKTRACE 1 \
    --setenv XDG_RUNTIME_DIR /run/user/1000 --setenv WAYLAND_DISPLAY wayland-9 \
    --setenv DBUS_SESSION_BUS_ADDRESS unix:path=/run/user/1000/bus --setenv XDG_CURRENT_DESKTOP COSMIC \
    /tmp/deepspace >"$log" 2>&1 &
  pid=$!
  alive() { kill -0 "$pid" 2>/dev/null || { cat "$log" >&2; die "$width wide: the program ended $1"; }; }
  for _ in $(seq 100); do
    vdesk sh swaymsg -t get_tree | grep -q deepspace && break; alive "before its window came"; sleep 0.1
  done
  sleep 1.5
  vdesk shot "$pics/$width-start.png" >/dev/null
  # Backward from the last button, "Choose a folder…", to the one before it, Home.
  press -M shift -k Tab -m shift; press -M shift -k Tab -m shift; press -k Return
  sleep 1.5
  vdesk shot "$pics/$width-scan.png" >/dev/null
  alive "when Home was pressed"
  grep -qs '/home/alex' "$home/.local/state/deepspace/recents.json" || die "$width wide: Home was not scanned"
  echo "$(now) ok: $width wide"
  end
done
