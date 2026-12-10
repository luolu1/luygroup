#!/usr/bin/env bash
# luygroup: cut over from Python (Docker, SQLite) to Rust (PostgreSQL).
# Run from anywhere; requires DATABASE_URL for the PostgreSQL instance.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUST_DIR="$ROOT/rust"
BIN="$RUST_DIR/target/release/luygroup"
SQLITE="$ROOT/data/groupguard.db"
PID_FILE="$ROOT/data/rust-luygroup.pid"
LOG="$ROOT/data/rust-luygroup.log"
WEB_PORT="${WEB_PORT:-8090}"
export GROUPGUARD_CONFIG="${GROUPGUARD_CONFIG:-$ROOT/config.json}"

die() { echo "ERROR: $*" >&2; exit 1; }
step() { echo; echo "==> $*"; }

: "${DATABASE_URL:?please export DATABASE_URL=postgres://user:pass@host:port/db}"
[ -x "$BIN" ] || die "missing release binary; build it: (cd $RUST_DIR && cargo build --release -p lg-app)"
[ -f "$SQLITE" ] || die "missing SQLite database: $SQLITE"
command -v psql >/dev/null || die "psql not found"
command -v curl >/dev/null || die "curl not found"

step "1/5 backup SQLite"
mkdir -p "$ROOT/data/optimization-backups"
BACKUP="$ROOT/data/optimization-backups/groupguard-pre-rust-$(date -u +%Y%m%d-%H%M%S).db"
cp "$SQLITE" "$BACKUP"
echo "backup: $BACKUP"

step "2/5 sync latest SQLite -> PostgreSQL (catches rows added since last sync)"
( cd "$ROOT" && DATABASE_URL="$DATABASE_URL" .venv/bin/python rust/scripts/migrate_sqlite_to_pg.py "$SQLITE" ) \
  || die "migration failed"

step "3/5 stop Python containers (bot + web)"
( cd "$ROOT" && docker compose stop groupguard-bot groupguard-web ) || true

step "4/5 start Rust (bot + web) on :$WEB_PORT"
cd "$RUST_DIR"
if command -v setsid >/dev/null 2>&1; then
  DATABASE_URL="$DATABASE_URL" WEB_HOST=0.0.0.0 WEB_PORT="$WEB_PORT" RUN_BOT=1 RUST_LOG=info \
    setsid "$BIN" >>"$LOG" 2>&1 &
else
  DATABASE_URL="$DATABASE_URL" WEB_HOST=0.0.0.0 WEB_PORT="$WEB_PORT" RUN_BOT=1 RUST_LOG=info \
    nohup "$BIN" >>"$LOG" 2>&1 &
fi
echo $! > "$PID_FILE"

step "5/5 health check"
for _ in $(seq 1 25); do
  sleep 1
  if curl -fsS "http://127.0.0.1:$WEB_PORT/healthz" >/dev/null 2>&1; then
    echo "cutover OK — Rust serving on :$WEB_PORT (pid $(cat "$PID_FILE"))"
    echo "logs: tail -f $LOG"
    exit 0
  fi
done
echo "health check failed; recent log:" >&2
tail -n 30 "$LOG" >&2 || true
die "cutover failed. Roll back with: bash $RUST_DIR/deploy/rollback.sh"
