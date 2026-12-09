#!/usr/bin/env python3
"""Migrate an existing luygroup SQLite database into PostgreSQL.

Usage:
    DATABASE_URL=postgres://user:pass@host:port/db \
        python3 rust/scripts/migrate_sqlite_to_pg.py data/groupguard.db

For every table present in both SQLite and PostgreSQL, copy the shared columns
via COPY ... FROM STDIN WITH (FORMAT csv) and then fix the id sequence.
NULL maps to an unquoted empty field; a NOT NULL text column maps an empty
value to a quoted empty string so the constraint holds.
"""
from __future__ import annotations

import io
import os
import sqlite3
import subprocess
import sys
from pathlib import Path


def psql(database_url: str, sql: str, *, stdin: bytes | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["psql", database_url, "-v", "ON_ERROR_STOP=1", "-c", sql],
        input=stdin,
        capture_output=True,
        check=False,
    )


def csv_field(value: object, not_null: bool) -> str:
    if value is None:
        return '""' if not_null else ""
    text = str(value)
    if text == "":
        return '""' if not_null else ""
    if any(ch in text for ch in (',', '"', '\n', '\r')):
        return '"' + text.replace('"', '""') + '"'
    return text


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: migrate_sqlite_to_pg.py <sqlite-path>", file=sys.stderr)
        return 2
    database_url = os.environ.get("DATABASE_URL", "").strip()
    if not database_url:
        print("DATABASE_URL is required", file=sys.stderr)
        return 2
    sqlite_path = Path(sys.argv[1])
    if not sqlite_path.exists():
        print(f"missing SQLite file: {sqlite_path}", file=sys.stderr)
        return 2

    con = sqlite3.connect(sqlite_path)
    con.row_factory = sqlite3.Row
    pg_meta = subprocess.run(
        ["psql", database_url, "-tA", "-F", "\t", "-c",
         "SELECT table_name, column_name, is_nullable FROM information_schema.columns "
         "WHERE table_schema='public'"],
        capture_output=True, check=True, text=True,
    ).stdout
    pg_cols: dict[str, dict[str, bool]] = {}
    for line in pg_meta.splitlines():
        parts = line.split("\t")
        if len(parts) == 3:
            pg_cols.setdefault(parts[0], {})[parts[1]] = parts[2] == "NO"
    sqlite_tables = {
        row[0]
        for row in con.execute(
            "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'"
        )
    }
    targets = sorted(sqlite_tables & set(pg_cols))
    print(f"tables in sqlite={len(sqlite_tables)} in pg={len(pg_cols)} to migrate={len(targets)}")

    total = 0
    for table in targets:
        sq_cols = [row[1] for row in con.execute(f'PRAGMA table_info("{table}")')]
        nullable = pg_cols[table]
        cols = [c for c in sq_cols if c in nullable]
        if not cols:
            print(f"  skip {table}: no shared columns")
            continue
        quoted = ", ".join(f'"{c}"' for c in cols)
        rows = con.execute(f'SELECT {quoted} FROM "{table}"').fetchall()
        buf = io.StringIO()
        for row in rows:
            buf.write(",".join(csv_field(row[c], nullable[c]) for c in cols))
            buf.write("\n")
        data = buf.getvalue().encode("utf-8")

        truncate = psql(database_url, f'TRUNCATE TABLE "{table}"')
        if truncate.returncode != 0:
            print(f"  FAIL truncate {table}: {truncate.stderr.decode().strip()}", file=sys.stderr)
            return 1
        copied = psql(database_url, f'COPY "{table}" ({quoted}) FROM STDIN WITH (FORMAT csv)', stdin=data)
        if copied.returncode != 0:
            print(f"  FAIL copy {table}: {copied.stderr.decode().strip()}", file=sys.stderr)
            return 1

        seq = subprocess.run(
            ["psql", database_url, "-tA", "-c", f"SELECT pg_get_serial_sequence('{table}','id')"],
            capture_output=True, text=True,
        ).stdout.strip()
        if seq:
            psql(database_url,
                 f"SELECT setval('{seq}', COALESCE((SELECT MAX(id) FROM \"{table}\"), 1), "
                 f"(SELECT MAX(id) FROM \"{table}\") IS NOT NULL)")
        total += len(rows)
        print(f"  {table}: {len(rows)} rows")

    print(f"done: {total} rows migrated")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
