#!/usr/bin/env bash
# luygroup: roll back from Rust back to the Python Docker deployment.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PID_FILE="$ROOT/data/rust-luygroup.pid"

if systemctl list-unit-files luygroup-rust.service >/dev/null 2>&1; then
  echo "stopping systemd service luygroup-rust"
  systemctl stop luygroup-rust 2>/dev/null || true
  systemctl disable luygroup-rust 2>/dev/null || true
fi
if [ -f "$PID_FILE" ]; then
  PID="$(cat "$PID_FILE")"
  echo "stopping Rust pid $PID"
  kill "$PID" 2>/dev/null || true
  sleep 2
  kill -9 "$PID" 2>/dev/null || true
  rm -f "$PID_FILE"
fi

echo "restarting Python containers"
( cd "$ROOT" && docker compose up -d )

for _ in $(seq 1 20); do
  sleep 1
  if curl -fsS "http://127.0.0.1:8090/healthz" >/dev/null 2>&1; then
    echo "rollback OK — Python serving on :8090"
    exit 0
  fi
done
echo "warning: Python health check did not pass; inspect: docker compose logs --tail=50" >&2
exit 1
