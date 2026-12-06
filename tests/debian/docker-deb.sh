#!/bin/sh
# Phase 10 - construit le .deb Tauri dans Debian 12, l'installe dans un conteneur VIERGE, verifie CLI + GUI (xvfb).
# Telecharge dans les conteneurs : apt (libwebkit2gtk-4.1-dev...), node 22 (nodejs.org), rustup. Rien sur l'hote.
set -e
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/dist/debian"; mkdir -p "$OUT"
[ "$SKIP_BUILD" = 1 ] || docker run --rm -v "$ROOT:/src:ro" -v "$OUT:/out" debian:12-slim sh -c '
  set -e
  apt-get update -qq >/dev/null
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq build-essential curl ca-certificates pkg-config xz-utils file \
    libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libssl-dev libayatana-appindicator3-dev patchelf dpkg-dev >/dev/null 2>&1
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal >/dev/null 2>&1 ; . /root/.cargo/env
  curl -sSfL https://nodejs.org/dist/v22.12.0/node-v22.12.0-linux-x64.tar.xz | tar -xJ -C /opt && export PATH=/opt/node-v22.12.0-linux-x64/bin:$PATH
  mkdir /work && cd /work && cp -r /src/backend /src/frontend . && rm -rf frontend/node_modules frontend/dist frontend/src-tauri/target backend/target
  (cd backend && cargo build --release -p rle-cli 2>&1 | tail -1)
  cd frontend && npm ci --silent 2>&1 | tail -2 && npx tauri build 2>&1 | tail -6
  cp src-tauri/target/release/bundle/deb/*.deb /out/
  ls -l /out
'
echo "--- installation dans un conteneur vierge"
docker run --rm -v "$OUT:/pkg:ro" debian:12-slim sh -c '
  set -e
  apt-get update -qq >/dev/null
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq /pkg/*.deb xvfb >/dev/null 2>&1
  dpkg -s rle-archive | grep -E "^(Package|Version|Depends)"
  rle --version
  mkdir -p /t/in && echo bonjour > "/t/in/$(printf "caf\303\251").txt"
  rle create --format zip /t/a.zip /t/in >/dev/null && rle test /t/a.zip && rle extract /t/a.zip /t/out >/dev/null && cat /t/out/in/caf*.txt; ls /t/out/in | od -c | head -2
  (xvfb-run -a rle-archive-app /t/a.zip >/tmp/gui.log 2>&1 & echo $! > /tmp/pid); sleep 8
  if pgrep -f rle-archive-app >/dev/null; then echo "GUI: processus vivant apres 8 s"; else echo "GUI: MORT"; cat /tmp/gui.log | tail -5; exit 1; fi
  DEBIAN_FRONTEND=noninteractive apt-get remove -y -qq rle-archive >/dev/null 2>&1; [ -e /usr/bin/rle ] && echo "RESTE rle" || echo "desinstallation: rle retire"; [ -e /usr/bin/rle-archive-app ] && echo "RESTE gui" || echo "gui retiree"
'
