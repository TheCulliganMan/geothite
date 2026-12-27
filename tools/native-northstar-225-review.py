#!/usr/bin/env python3
"""Sequential native 225-species battle review; no save, campaign, build or deploy.

Requires final compiled immersive_battle_3d executable and its build receipt,
native Dex export for the *same* pack, and a new/verified target output.
Each species gets the renderer's same-state 3D/2D pair and paired-state proof.
The 2D image is the exact native comparison, not a generic 3D fallback.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import time
import zlib

SCHEMA = 1
COUNT = 225
SHA = re.compile(r"^[0-9a-f]{64}$")
COMMIT = re.compile(r"^[0-9a-f]{40}$")
ERROR_RE = re.compile(r"failed to process shader|failed to create shader|Validation Error|panicked|capture failed:|paired capture rejected", re.I)

def digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()

def load(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))

def write_json(path, obj):
    dest = path.with_name(path.name + ".tmp")
    with dest.open("w", encoding="utf-8") as file:
        json.dump(obj, file, indent=2, sort_keys=True)
        file.write("\n")
        file.flush()
        os.fsync(file.fileno())
    os.replace(dest, path)

def require(cond, message):
    if not cond:
        raise ValueError(message)

def roster(records, provenance, pack_sha):
    require(provenance.get("pack_sha256", "").lower() == pack_sha, "native Dex provenance does not identify this exact pack")
    require(provenance.get("species") == COUNT and len(records) == COUNT, "expected exactly 225 native species")
    result = []
    for record in records:
        name, number, native_id = record["name"].upper(), record["number"], record["id"]
        require(re.fullmatch(r"[A-Z0-9_]+", name) is not None, f"invalid native species token {name!r}")
        require(re.fullmatch(r"MN_[0-9]+", native_id) is not None, f"invalid MN native ID {native_id!r}")
        require(type(number) is int, f"invalid Dex number {number!r}")
        result.append({"name": name, "number": number, "id": native_id})
    require(len({r["name"] for r in result}) == COUNT and len({r["id"] for r in result}) == COUNT, "duplicate native names or IDs")
    require({r["number"] for r in result} == set(range(1, COUNT + 1)), "Dex numbers must be exactly 1..225")
    return sorted(result, key=lambda r: r["number"])

def png_size(path):
    # No third-party dependencies; verify complete native PNG chunks and CRC.
    with path.open("rb") as f:
        require(f.read(8) == b"\x89PNG\r\n\x1a\n", f"{path}: not a PNG")
        size = None
        idat = False
        while True:
            header = f.read(8)
            require(len(header) == 8, f"{path}: truncated PNG")
            n, kind = struct.unpack(">I4s", header)
            require(n <= 128 * 1024 * 1024, f"{path}: invalid PNG chunk length")
            data = f.read(n); crc = f.read(4)
            require(len(data) == n and len(crc) == 4, f"{path}: truncated PNG chunk")
            require(zlib.crc32(kind + data) == struct.unpack(">I", crc)[0], f"{path}: PNG CRC mismatch")
            if size is None:
                require(kind == b"IHDR" and n == 13, f"{path}: missing IHDR")
                size = struct.unpack(">II", data[:8])
            if kind == b"IDAT":
                idat = True
            if kind == b"IEND":
                require(n == 0 and idat and not f.read(1), f"{path}: invalid PNG terminator")
                return size

def parse_presentation(path, expected):
    raw = path.read_text(encoding="utf-8-sig")
    require(re.search(r"(?m)^state_preserved=true$", raw) is not None, "native two-view fixture did not hold the original state")
    pattern = r"(?m)^presentation=battle\|([^|]+)\|modeled=(\[[^\r\n]*?\])\|source=(\[[^\r\n]*?\])\|fallback=([^\r\n]+)$"
    match = re.search(pattern, raw)
    require(match is not None, "missing native battle model identity from paired-state proof")
    modeled, source = json.loads(match[2]), json.loads(match[3])
    require(expected in {n.upper() for n in modeled}, f"{expected}: exact requested regional model absent: {modeled}")
    require(not source, f"{expected}: native source-art fallback {source}")
    # Scenery camera fallback is distinct from a monster fallback and is
    # retained in the receipt for visual critique; never disguise it.
    return {"map": match[1], "modeled_species": modeled,
            "source_art_species": source, "scenery_fallback": match[4]}

def inspect_files(folder, species, size):
    names = ("native-3d.png", "native-2d.png", "native-3d.paired-state.txt", "native.log")
    paths = {name: folder / name for name in names}
    for name, path in paths.items():
        require(path.is_file() and path.stat().st_size > 0, f"missing/empty {name}")
    for name in names[:2]:
        require(png_size(paths[name]) == size, f"unexpected image dimensions for {name}")
    log = paths["native.log"].read_text(encoding="utf-8", errors="replace")
    require(ERROR_RE.search(log) is None, "native renderer failure in log")
    for name in names[:2]:
        require(any("verified visible Bevy screenshot:" in line and name in line for line in log.splitlines()),
                f"renderer didn't verify visible {name}")
    proof = parse_presentation(paths[names[2]], species)
    return proof, {name: {"sha256": digest(path), "bytes": path.stat().st_size} for name, path in paths.items()}

def valid_resume(folder, entry, identity, size):
    try:
        receipt = load(folder / "receipt.json")
        require(receipt.get("status") == "success" and receipt.get("identity") == identity and receipt.get("species") == entry,
                "receipt identity differs")
        actual, hashes = inspect_files(folder, entry["name"], size)
        require(receipt.get("native") == actual and receipt.get("files") == hashes,
                "receipt/image/log/proof hash mismatch")
        return True
    except (OSError, TypeError, ValueError, KeyError):
        return False

def env_for_review(timeout):
    # Inherit only normal host configuration, remove stale QA controls that
    # could trigger a walk, trainer event, save interaction or source fallback.
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith("CRYSTAL_")}
    env.update(RUST_MIN_STACK="67108864", CRYSTAL_RENDER_TEST_HEADLESS="1",
               CRYSTAL_RENDER_TEST_CAPTURE_TARGET="image", CRYSTAL_RENDER_TEST_SECOND_VIEW="toggle",
               CRYSTAL_RENDER_QUALITY="high",
               CRYSTAL_RENDER_TEST_CAPTURE_TIMEOUT_SECS=str(timeout))
    return env

def run_native(command, cwd, env, path, timeout):
    with path.open("wb") as log:
        try:
            completed = subprocess.run(command, cwd=cwd, env=env, stdout=log, stderr=subprocess.STDOUT,
                                       timeout=timeout, check=False, shell=False, stdin=subprocess.DEVNULL)
            return completed.returncode, None
        except subprocess.TimeoutExpired:
            return None, f"native process timed out after {timeout}s"
        except OSError as error:
            return None, str(error)

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    for option in ("exe", "build-receipt", "pack", "dex-dir", "out", "cwd"):
        ap.add_argument("--" + option, required=True, type=Path)
    ap.add_argument("--source", required=True, help="exact 40-character source commit from the final native build receipt")
    ap.add_argument("--size", default="1024x576")
    ap.add_argument("--timeout", type=int, default=120, help="native capture seconds, 60..300; OS timeout adds 20s")
    ap.add_argument("--start", type=int, default=1)
    ap.add_argument("--end", type=int, default=225)
    args = ap.parse_args()
    require(COMMIT.fullmatch(args.source), "exact 40-character source hash required")
    require(60 <= args.timeout <= 300, "native timeout must be 60..300")
    require(1 <= args.start <= args.end <= COUNT, "invalid bounded Dex range")
    size = tuple(map(int, args.size.split("x")))
    require(len(size) == 2 and all(256 <= x <= 4096 for x in size), "invalid capture size")
    exe, pack, cwd, out = (p.resolve() for p in (args.exe, args.pack, args.cwd, args.out))
    require("target" in out.parts, "output must remain under ignored target/")
    require(exe.is_file() and pack.is_file() and cwd.is_dir(), "missing native executable, pack or working directory")
    build = load(args.build_receipt)
    exe_sha, pack_sha = digest(exe), digest(pack)
    require(build.get("source", "").lower() == args.source and build.get("battle", "").lower() == exe_sha,
            "actual executable differs from exact final native build receipt")
    records_path, provenance_path = args.dex_dir / "records.json", args.dex_dir / "provenance.json"
    records, provenance = load(records_path), load(provenance_path)
    entries = roster(records, provenance, pack_sha)
    identity = {"schema": SCHEMA, "source": args.source, "executable_sha256": exe_sha,
                "build_receipt_sha256": digest(args.build_receipt), "pack_sha256": pack_sha,
                "dex_records_sha256": digest(records_path), "dex_provenance_sha256": digest(provenance_path),
                "harness_sha256": digest(Path(__file__).resolve()), "size": list(size),
                "native_capture_timeout": args.timeout, "render_quality": "high", "paired_state": True}
    out.mkdir(exist_ok=True, parents=True)
    lock = out / ".native-review.lock"
    fd = os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
    os.write(fd, f"{os.getpid()}\n".encode()); os.close(fd)
    try:
        manifest = out / "manifest.json"
        if manifest.exists():
            require(load(manifest) == {"identity": identity, "roster": entries},
                    "resume denied: source, pack, executable, roster, harness or settings changed; choose new target directory")
        else:
            require(not any(p.name != lock.name for p in out.iterdir()), "nonempty output lacks authenticated manifest")
            write_json(manifest, {"identity": identity, "roster": entries})
        env = env_for_review(args.timeout)
        # Current native executable validates pack-backed regional skins from
        # the exact actual pack before any render. Reject incomplete catalog.
        code, err = run_native([str(exe), str(pack), "--catalog"], cwd, env, out / "catalog.log", args.timeout + 20)
        catalog_log = (out / "catalog.log").read_text(encoding="utf8", errors="replace")
        require(code == 0 and err is None and re.search(r"(?m)^225 regional species with pack-backed articulated models\r?$", catalog_log),
                "native regional catalog failed or didn't report all 225; inspect catalog.log")
        counts = {"success": 0, "failed": 0}
        for entry in entries:
            if not args.start <= entry["number"] <= args.end:
                continue
            folder = out / f"{entry['number']:03d}-{entry['id']}-{entry['name'].lower()}"
            if valid_resume(folder, entry, identity, size):
                counts["success"] += 1
                print(f"RESUME {entry['number']:03d} {entry['name']}", flush=True)
                continue
            folder.mkdir(exist_ok=True)
            # Old screenshots may be useful evidence of a failure but never
            # count as a retry. Retire only known files, under this ID folder.
            prior = [folder / name for name in ("native-3d.png", "native-2d.png", "native-3d.paired-state.txt", "native.log", "receipt.json") if (folder / name).exists()]
            if prior:
                archive = folder / f"attempt-{time.time_ns()}"
                archive.mkdir()
                for file in prior:
                    file.replace(archive / file.name)
            receipt = {"species": entry, "identity": identity, "status": "failed"}
            start = time.monotonic()
            command = [str(exe), str(pack), "--wild-species", entry["name"], "--size", args.size,
                       "--screenshot", str(folder / "native-3d.png"), "--second", str(folder / "native-2d.png")]
            code, err = run_native(command, cwd, env, folder / "native.log", args.timeout + 20)
            receipt.update(exit_code=code, seconds=round(time.monotonic() - start, 3))
            try:
                require(err is None and code == 0, err or f"native exit {code}")
                proof, files = inspect_files(folder, entry["name"], size)
                receipt.update(status="success", native=proof, files=files)
            except (ValueError, TypeError, OSError, KeyError) as error:
                receipt["reason"] = str(error)
                receipt["failure_files"] = {p.name: digest(p) for p in folder.iterdir() if p.is_file()}
            write_json(folder / "receipt.json", receipt)
            counts[receipt["status"]] += 1
            print(f"{receipt['status'].upper()} {entry['number']:03d} {entry['name']} {receipt['seconds']}s {receipt.get('reason', '')}", flush=True)
        # Final summary counts only fully revalidated receipts across all 225,
        # including previous authenticated resume chunks.
        rows = []
        for entry in entries:
            folder = out / f"{entry['number']:03d}-{entry['id']}-{entry['name'].lower()}"
            good = valid_resume(folder, entry, identity, size)
            status = "success" if good else "failed" if (folder / "receipt.json").is_file() else "pending"
            rows.append({**entry, "status": status, "path": folder.name})
        summary = {status: sum(row["status"] == status for row in rows) for status in ("success", "failed", "pending")}
        write_json(out / "summary.json", {"identity": identity, "counts": summary, "species": rows})
        print(json.dumps(summary), flush=True)
        return 1 if counts["failed"] or summary["failed"] else 0
    finally:
        lock.unlink()

if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, TypeError, KeyError) as e:
        print(f"native species review rejected: {e}", file=sys.stderr)
        sys.exit(2)
