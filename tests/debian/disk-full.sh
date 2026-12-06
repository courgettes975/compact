#!/bin/sh
# Phase 11 (SEC-010) - disque plein : tmpfs de 3 Mio dans un conteneur Debian 12 jetable.
# Verifie, pour zip/7z/tar.gz : create vers le volume plein -> erreur (rc 2) et AUCUNE archive partielle ;
# extract vers le volume plein -> erreur (rc 2) et AUCUN fichier tronque (chaque fichier present est complet).
set -e
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
docker run --rm --tmpfs /small:rw,size=3m -v "$ROOT:/src:ro" debian:12-slim sh -c '
  set -e
  apt-get update -qq >/dev/null
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq build-essential curl ca-certificates pkg-config >/dev/null
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal >/dev/null 2>&1; . /root/.cargo/env
  mkdir /work && cp -r /src/backend /work/backend && cd /work/backend && cargo build --release -p compact-cli 2>&1 | tail -1
  R=/work/backend/target/release/compact-cli
  mkdir -p /data/in && for i in 1 2 3; do head -c 2000000 /dev/urandom > /data/in/f$i.bin; done
  (cd /data/in && sha256sum f*.bin > /data/ref.sha)
  fail=0
  for fmt in zip 7z tar.gz; do
    # 1) creation vers le volume plein
    rm -rf /small/*; set +e; $R create --format $fmt /small/a.$fmt /data/in >/dev/null 2>/tmp/e; rc=$?; set -e
    if [ $rc -ne 2 ] || [ -e /small/a.$fmt ]; then echo "FAIL create $fmt: rc=$rc partielle=$(ls /small)"; fail=1; else echo "create $fmt: rc=2, aucune archive partielle"; fi
    # 2) extraction vers le volume plein (archive creee hors volume)
    $R create --format $fmt /data/ok.$fmt /data/in >/dev/null
    rm -rf /small/*; set +e; $R extract /data/ok.$fmt /small/out >/dev/null 2>/tmp/e; rc=$?; set -e
    bad=0; for f in $(find /small/out -type f 2>/dev/null); do b=$(basename $f); exp=$(grep " $b\$" /data/ref.sha | cut -d" " -f1); got=$(sha256sum $f | cut -d" " -f1); [ "$exp" = "$got" ] || bad=1; done
    if [ $rc -ne 2 ] || [ $bad -ne 0 ]; then echo "FAIL extract $fmt: rc=$rc tronque=$bad"; fail=1; else echo "extract $fmt: rc=2, $(find /small/out -type f | wc -l) fichier(s) complet(s), aucun tronque"; fi
    rm -f /data/ok.$fmt
  done
  [ $fail -eq 0 ] && echo "DISQUE-PLEIN OK (zip, 7z, tar.gz)" || { echo "DISQUE-PLEIN ECHEC"; exit 1; }
'
