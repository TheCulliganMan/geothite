"""Isolated queue regressions. These tests never invoke Cargo or load a game."""

from contextlib import ExitStack
import multiprocessing
from pathlib import Path
import tempfile
import time
import unittest
from unittest.mock import patch

import build_inputs
import build_queue
import build_state


def join_request(state, result):
    build_state.STATE = state
    try:
        with build_state.slot("renderer", "same-inputs") as owner:
            result.send(owner)
    except RuntimeError:
        result.send("failed")
    finally:
        result.close()


class BuildQueueTests(unittest.TestCase):
    def setUp(self):
        stack = ExitStack()
        self.addCleanup(stack.close)
        self.root = Path(stack.enter_context(tempfile.TemporaryDirectory())).resolve()
        self.state = self.root / ".local/builds"
        for module in (build_queue, build_state, build_inputs):
            stack.enter_context(patch.multiple(module, ROOT=self.root, STATE=self.state))
        stack.enter_context(patch.object(build_queue, "READY", self.state / "ready"))

    def test_claiming_a_parent_or_child_is_atomic(self):
        build_state.claims("map", ["crates/view/map.rs"])
        with self.assertRaisesRegex(ValueError, "map already claims"):
            build_state.claims("art", ["art", "crates/view"])
        self.assertEqual(set(build_state.read_json(self.state / "claims.json")), {"map"})
        build_state.claims("map", release=True)
        build_state.claims("art", ["crates/view"])
        with self.assertRaises(ValueError):
            build_state.claims("map", ["crates/view/map.rs"])
        with patch.object(time, "time", return_value=time.time() + build_state.CLAIM_SECONDS + 1):
            build_state.claims("map", ["crates/view/map.rs"])
        with self.assertRaises(ValueError):
            build_state.claims("outside", ["../other"])

    def test_another_process_receives_the_same_success_or_failure(self):
        context = multiprocessing.get_context("spawn")
        for fail in (False, True):
            with self.subTest(failure=fail):
                reader, writer = context.Pipe(duplex=False)
                worker = context.Process(target=join_request, args=(self.state, writer))
                try:
                    try:
                        with build_state.slot("renderer", "same-inputs") as owner:
                            self.assertTrue(owner)
                            worker.start()
                            writer.close()
                            deadline = time.monotonic() + 10
                            while len(list(self.state.glob("job-*.json"))) < 2:
                                self.assertLess(time.monotonic(), deadline)
                                time.sleep(0.05)
                            if fail:
                                raise ValueError("compile error")
                    except ValueError as error:
                        self.assertEqual(str(error), "compile error")
                    self.assertTrue(reader.poll(10))
                    self.assertEqual(reader.recv(), "failed" if fail else False)
                finally:
                    reader.close()
                    writer.close()
                    worker.join(5)
                    if worker.is_alive():
                        worker.terminate()
                        worker.join()
                self.assertEqual(worker.exitcode, 0)
                self.assertFalse(list(self.state.glob("job-*.json")))

    def test_abandoned_ticket_does_not_hold_the_queue(self):
        build_state.write_json(self.state / "job-gone.json", {"submitted": 1, "state": "building"})
        with build_state.slot("game", immediate=True) as owner:
            self.assertTrue(owner)
            self.assertFalse((self.state / "job-gone.json").exists())

    def test_working_edits_cannot_mutate_the_compiler_input(self):
        directory = build_inputs.managed_root()
        source = self.root / "game.rs"
        source.write_bytes(b"old")
        files = {source.name: build_inputs.sha256(source)}
        with patch.object(build_inputs, "paths", return_value=[source.name]):
            with build_inputs.frozen(directory, "game", files, "native") as frozen:
                source.write_bytes(b"new")
                self.assertEqual((frozen / source.name).read_bytes(), b"old")
            self.assertFalse(frozen.exists())
            with self.assertRaises(build_state.InputsChanged):
                with build_inputs.frozen(directory, "game", files, "native"):
                    self.fail("Stale input was admitted")
        self.assertFalse(frozen.exists())
        self.assertEqual(source.read_bytes(), b"new")

    def test_published_renderer_is_independent_of_linker_output(self):
        directory = build_inputs.managed_root()
        linker = self.root / ("capture-map" + build_queue.EXE)
        linker.write_bytes(b"one")
        receipt = build_queue.publish("renderer", directory, [linker], "key")
        linker.write_bytes(b"two")
        self.assertTrue(build_queue.intact(receipt))
        Path(receipt["path"]).write_bytes(b"tampered")
        self.assertFalse(build_queue.intact(receipt))

    def test_clean_protects_adopted_cache_packs_and_busy_jobs(self):
        external = self.root / "target/adopted"
        external.mkdir(parents=True)
        keep = external / ".rustc_info.json"
        keep.write_text("{}")
        build_state.write_json(self.root / ".local/build-config.json", {"native_cache": str(external)})
        pack = self.root / "content-packs/keep.crystalpack"
        pack.parent.mkdir()
        pack.write_bytes(b"keep")
        directory = build_inputs.managed_root()
        (directory / "cargo").mkdir()
        with patch.object(build_queue, "active_tools", return_value=["cargo"]):
            with self.assertRaises(RuntimeError):
                build_queue.clean()
        self.assertTrue((directory / "cargo").exists())
        with patch.object(build_queue, "active_tools", return_value=[]):
            build_queue.clean()
        self.assertFalse((directory / "cargo").exists())
        self.assertTrue(keep.is_file())
        self.assertEqual(pack.read_bytes(), b"keep")


if __name__ == "__main__":
    unittest.main()
