"""Short-lived local build requests and advisory file claims for one checkout."""

from contextlib import contextmanager
import errno
import json
import os
from pathlib import Path
import re
import tempfile
import time
import uuid

if os.name == "nt":
    import msvcrt
else:
    import fcntl


ROOT = Path(__file__).resolve().parents[1]
STATE = ROOT / ".local" / "builds"
CLAIM_SECONDS = 4 * 60 * 60


class InputsChanged(Exception):
    """The requested bytes changed before the build could start."""


def read_json(path, default=None):
    try:
        return json.loads(path.read_bytes())
    except FileNotFoundError:
        return default


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as file:
        temporary = Path(file.name)
        file.write(json.dumps(value, sort_keys=True).encode())
    try:
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)


@contextmanager
def lock(name, *, wait=True):
    """Lock one stable byte. Owner process exit releases it, even on Windows."""
    STATE.mkdir(parents=True, exist_ok=True)
    with (STATE / (name + ".lock")).open("a+b") as handle:
        while True:
            try:
                if os.name == "nt":
                    handle.seek(0)
                    msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
                else:
                    fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
                break
            except OSError as error:
                if error.errno not in (errno.EACCES, errno.EAGAIN, errno.EDEADLK):
                    raise
                if not wait:
                    yield False
                    return
                time.sleep(0.2)
        yield True


def claimed_path(value):
    path = (ROOT / value).resolve()
    if not path.is_relative_to(ROOT) or path == ROOT:
        raise ValueError(f"Claim a file or subdirectory in this checkout: {value}")
    relative = path.relative_to(ROOT)
    if relative.parts[0].lower() in {".git", ".local", "target", "content-packs"}:
        raise ValueError(f"Claim source paths only: {value}")
    return relative.as_posix()


def claims(agent=None, paths=(), *, release=False):
    """Renew all of an agent's claims together or reject the entire request."""
    if agent is not None and not re.fullmatch(r"[a-zA-Z0-9_.-]{1,80}", agent):
        raise ValueError("Use a short task name with letters, numbers, dots, underscores or dashes")
    requested = {claimed_path(value) for value in paths}
    table = STATE / "claims.json"
    with lock("state"):
        now = time.time()
        active = {name: item for name, item in read_json(table, {}).items()
                  if item["expires"] > now}
        if release:
            active.pop(agent, None)
        elif agent:
            for other, entry in active.items():
                if agent == other:
                    continue
                for held in entry["paths"]:
                    for wanted in requested:
                        if (Path(held).is_relative_to(wanted) or Path(wanted).is_relative_to(held)):
                            raise ValueError(f"{other} already claims {held} (overlaps {wanted})")
            requested.update(active.get(agent, {}).get("paths", []))
            active[agent] = {"expires": now + CLAIM_SECONDS, "paths": sorted(requested)}
        write_json(table, active)
    for name, item in active.items():
        minutes = max(1, round((item["expires"] - now) / 60))
        print(f"{name}  {minutes}m  " + "  ".join(item["paths"]))
    if not active:
        print("No active file claims")


def requests(own=None):
    """Read the queue under the state lock. A dead caller cannot block the line."""
    pending = []
    for path in STATE.glob("job-*.json"):
        if path.stem != own:
            with lock(path.stem, wait=False) as abandoned:
                if abandoned:
                    path.unlink()
            if abandoned:
                path.with_suffix(".lock").unlink(missing_ok=True)
                continue
        pending.append((path, read_json(path)))
    return sorted(pending, key=lambda row: row[1]["submitted"])


def status():
    with lock("state"):
        jobs = requests()
        for _, job in jobs:
            elapsed = int((time.time_ns() - job["submitted"]) / 1e9)
            print(f"{job['state']:9} {job['task']:22} {job['owner']}  "
                  f"pid={job['pid']}  {elapsed}s  {job['key'][:12]}")
        if not jobs:
            print("No pending builds")
        for path in sorted((STATE / "ready").glob("*.json")):
            receipt = read_json(path)
            print(f"ready     {path.stem:22} {receipt['key'][:12]}  {receipt['path']}")


@contextmanager
def slot(task, key="", *, immediate=False):
    """FIFO admission for one heavy job. Share a result with identical live waiters."""
    name = "job-" + uuid.uuid4().hex
    path = STATE / (name + ".json")
    owner = os.getenv("GEOTHITE_AGENT") or os.getenv("CODEX_THREAD_ID") or "local"
    job = {"task": task, "key": key, "pid": os.getpid(), "owner": owner, "state": "queued"}
    try:
        with lock(name):
            with lock("state"):
                job["submitted"] = time.time_ns()
                write_json(path, job)
            try:
                announced = False
                while True:
                    with lock("state"):
                        pending = requests(name)
                        job = read_json(path)
                        if job["state"] == "failed":
                            raise RuntimeError(f"Shared {task} build failed. See the owner's diagnostics.")
                        if job["state"] == "changed":
                            raise InputsChanged
                        if job["state"] == "done":
                            break
                        # Give completed waiters time to consume their result before
                        # another configuration can replace it in the shared cache.
                        first = next(p for p, j in pending if j["state"] == "queued")
                        if first == path and all(j["state"] == "queued" for _, j in pending):
                            job["state"] = "building"
                            write_json(path, job)
                            break
                        if immediate:
                            raise RuntimeError("Build queue is busy. Nothing was removed.")
                    if not announced:
                        print(f"Queued {task}. Run just builds to see the owner.", flush=True)
                        announced = True
                    time.sleep(1)
                if job["state"] == "done":
                    yield False
                    return
                outcome = "failed"
                try:
                    yield True
                    outcome = "done"
                except InputsChanged:
                    outcome = "changed"
                    raise
                finally:
                    with lock("state"):
                        if key:
                            for follower, other in requests(name):
                                if other["state"] == "queued" and other["key"] == key:
                                    other["state"] = outcome
                                    write_json(follower, other)
                        path.unlink(missing_ok=True)
            finally:
                with lock("state"):
                    path.unlink(missing_ok=True)
    finally:
        path.with_suffix(".lock").unlink(missing_ok=True)
