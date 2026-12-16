"""Offline Linux snapshot and isolated restore. See docs/northstar-recovery.md."""

import argparse
import fcntl
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile


VERSION = "northstar-private-v1"
TABLES = ("users.json", "ratings.json", "leaderboards.json", "safety.json")
MAX_TABLE = 32 * 1024 * 1024
MAX_ARCHIVE = 192 * 1024 * 1024
MAX_PLAYERS = 65_536


def require(condition):
    if not condition:
        raise ValueError("invalid private snapshot or volume")


def read(path, limit):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as file:
        info = os.fstat(file.fileno())
        require(stat.S_ISREG(info.st_mode) and info.st_size <= limit)
        data = file.read(limit + 1)
        require(len(data) == info.st_size)
        return data


def write(path, data):
    with path.open("xb") as file:
        file.write(data)
        file.flush()
        os.fsync(file.fileno())


def unique(pairs):
    result = dict(pairs)
    require(len(pairs) == len(result))
    return result


def decode(raw):
    value = json.loads(raw.decode("utf-8"), object_pairs_hook=unique)
    require(isinstance(value, dict))
    return value


def encode(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False, separators=(",", ":")).encode()


def player(text):
    return re.fullmatch(r"[1-9][0-9]{0,19}", text) and int(text) < 2**64


def verifier(text):
    return isinstance(text, str) and re.fullmatch(r"[A-Za-z0-9_-]{43}", text)


def validate(snapshot):
    require(set(snapshot) == {"format", "tables", "sessions"})
    require(snapshot["format"] == VERSION)
    tables = snapshot["tables"]
    require(isinstance(tables, dict) and set(tables) == set(TABLES))
    for name, table in tables.items():
        if table is None:
            continue
        require(isinstance(table, dict) and len(encode(table)) <= MAX_TABLE)
        if name == "ratings.json":
            require(set(table) == {"version", "ratings"} and table["version"] == 1)
            require(isinstance(table["ratings"], dict))
            require(all(type(n) is int and 100 <= n <= 5000 for n in table["ratings"].values()))
        elif name == "users.json":
            require(all(isinstance(n, str) for n in table.values()))
        else:
            require(all(isinstance(row, dict) for row in table.values()))
    rows = snapshot["sessions"]
    require(isinstance(rows, dict) and len(rows) <= MAX_PLAYERS)
    for key, row in rows.items():
        require(player(key) and isinstance(row, dict) and set(row) == {"session", "recovery"})
        require(row["recovery"] is None or verifier(row["recovery"]))
        session = row["session"]
        if session is not None:
            times = {"absolute_until", "idle_until", "retry_until"}
            require(isinstance(session, dict) and set(session) == times | {"key"})
            require(verifier(session["key"]))
            require(all(type(session[t]) is int and 0 <= session[t] < 2**64 for t in times))
            require(max(session["idle_until"], session["retry_until"]) <= session["absolute_until"])


def collect(source, legacy, uninitialized):
    snapshot = {"format": VERSION, "tables": {}, "sessions": {}}
    sessions = source / "sessions"
    if legacy:
        require(not os.path.lexists(sessions) and not os.path.lexists(source / "safety.json"))
    for name in TABLES:
        if (name == "safety.json" and legacy) or name in uninitialized:
            require(not os.path.lexists(source / name))
            snapshot["tables"][name] = None
        else:
            snapshot["tables"][name] = decode(read(source / name, MAX_TABLE))
    if not legacy:
        rows = snapshot["sessions"]
        for path in sessions.iterdir():
            if path.name in (".lock", ".pending", "revoke", "revoke.new"):
                continue
            require(path.suffix == ".json" and player(path.stem) and len(rows) < MAX_PLAYERS)
            rows[path.stem] = decode(read(path, 1024))
        # Include pending per-player revocations even if the server stopped
        # before its next watch cycle. Every restored record becomes retired.
        if os.path.lexists(sessions / "revoke"):
            control = read(sessions / "revoke", MAX_PLAYERS * 22).decode("ascii")
            for line in map(str.strip, control.splitlines()):
                if line and line != "all":
                    require(player(line))
                    rows.setdefault(line, {"session": None, "recovery": None})
    validate(snapshot)
    data = encode(snapshot)
    require(len(data) <= MAX_ARCHIVE - 1024 * 1024)
    return data


def backup(args):
    source = args.source.resolve(strict=True)
    require(args.output.resolve() != source and source not in args.output.resolve().parents)
    lock = source if args.legacy else source / "sessions" / ".lock"
    if not args.legacy:
        require(stat.S_ISDIR((source / "sessions").lstat().st_mode))
    fd = os.open(lock, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    try:
        if not args.legacy:
            require(stat.S_ISREG(os.fstat(fd).st_mode))
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        plaintext = collect(source, args.legacy, args.uninitialized)
    finally:
        os.close(fd)
    encrypted = subprocess.check_output(
        ["age", "--encrypt", "-R", args.recipients], input=plaintext
    )
    require(0 < len(encrypted) <= MAX_ARCHIVE)
    args.output.mkdir(mode=0o700)
    archive = args.output / "snapshot.age"
    write(archive, encrypted)
    subprocess.run([
        "minisign", "-S", "-s", args.signing_key, "-m", archive,
        "-x", args.output / "snapshot.sig",
    ], check=True)


def restore(args):
    # Verify an immutable local copy and decrypt exactly those bytes. Never
    # unpack file paths, permissions, symlinks or commands from the archive.
    encrypted = read(args.source / "snapshot.age", MAX_ARCHIVE)
    signature = read(args.source / "snapshot.sig", 64 * 1024)
    with tempfile.TemporaryDirectory() as tmp:
        archive = Path(tmp) / "snapshot.age"
        sig = Path(tmp) / "snapshot.sig"
        write(archive, encrypted)
        write(sig, signature)
        subprocess.run([
            "minisign", "-V", "-q", "-p", args.verify_key, "-m", archive, "-x", sig,
        ], check=True)
    plaintext = subprocess.check_output(["age", "--decrypt", "-i", args.identity], input=encrypted)
    require(len(plaintext) <= MAX_ARCHIVE)
    snapshot = decode(plaintext)
    validate(snapshot)
    args.output.mkdir(mode=0o700)
    sessions = args.output / "sessions"
    sessions.mkdir(mode=0o700)
    write(sessions / "revoke", b"all\n")
    for key in snapshot["sessions"]:
        write(sessions / f"{key}.json", b'{"session":null,"recovery":null}')
    for name in TABLES:
        if snapshot["tables"][name] is not None:
            write(args.output / name, encode(snapshot["tables"][name]))


def main():
    os.umask(0o077)
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(required=True)
    save = actions.add_parser("backup")
    save.add_argument("--stopped", action="store_true", required=True)
    save.add_argument("--legacy", action="store_true", help="pre-session volume only")
    save.add_argument("--uninitialized", action="append", choices=TABLES, default=[],
                      help="a table known to have never been written, repeatable")
    save.add_argument("--recipients", type=Path, required=True)
    save.add_argument("--signing-key", type=Path, required=True)
    save.set_defaults(run=backup)
    load = actions.add_parser("restore")
    load.add_argument("--identity", type=Path, required=True)
    load.add_argument("--verify-key", type=Path, required=True)
    load.set_defaults(run=restore)
    for action in (save, load):
        action.add_argument("source", type=Path)
        action.add_argument("output", type=Path)
    args = parser.parse_args()
    require(sys.platform == "linux" and not os.path.lexists(args.output))
    args.run(args)
    for path in (args.output / "sessions", args.output, args.output.parent):
        if path.is_dir():
            fd = os.open(path, os.O_DIRECTORY | os.O_RDONLY)
            try:
                os.fsync(fd)
            finally:
                os.close(fd)
    print("Snapshot operation completed.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.SubprocessError, RecursionError, TypeError):
        sys.exit("Snapshot operation failed. Quarantine any partial output and keep the source intact.")
