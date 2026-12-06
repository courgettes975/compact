#!/bin/sh
# Phase 10 - build + tests du backend (compact-core + CLI) sur Debian, dans un conteneur jetable.
# Usage (depuis la racine du depot) : sh tests/debian/docker-test.sh [debian:12-slim]
# Telecharge : paquets apt (build-essential, curl, 7zip) et rustup (toolchain stable) DANS le conteneur.
set -e
IMG="${1:-debian:12-slim}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
docker run --rm -v "$ROOT:/src:ro" "$IMG" sh -c '
  set -e
  apt-get update -qq >/dev/null
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq build-essential curl ca-certificates pkg-config >/dev/null
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal >/dev/null 2>&1
  . /root/.cargo/env
  cat /etc/os-release | head -2; rustc --version
  mkdir /work && cp -r /src/backend /work/backend && cd /work/backend
  cargo test --release 2>&1 | grep -E "^test result|FAILED|panicked|error" 
  cargo build --release -p compact-cli 2>&1 | tail -1
  R=./target/release/compact-cli
  mkdir -p /tmp/in/sub && echo bonjour > "/tmp/in/sub/caf\303\251 a.txt"
  for f in zip 7z tar tar.gz tar.xz; do
    $R create --format $f /tmp/o.$f /tmp/in >/dev/null && $R test /tmp/o.$f >/dev/null && echo "CLI $f : create+test OK"
  done
  export X=secret; $R create --profile secure --password-env X /tmp/s.7z /tmp/in >/dev/null && $R extract --password-env X /tmp/s.7z /tmp/out >/dev/null && ls -R /tmp/out | head -5
  echo FIN-OK
'
