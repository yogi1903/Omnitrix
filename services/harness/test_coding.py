"""Disposable acceptance fixtures. Opt in to WSL testing with OMNI_TEST_BUILD=1."""

import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import checkpoints
import worker


class CodingTests(unittest.TestCase):
    def setUp(self):
        base = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(patch.object(worker.runtime, "DATA", base / "profile"))
        self.root = base / "project"
        self.root.mkdir()
        self.src = self.root / "demo.py"
        self.src.write_bytes(b"def hello():\r\n    return 1\r\n")
        self.old = self.src.read_bytes()
        self.events = []
        self.mode = {}
        self.batch = "/edit " + json.dumps(
            [
                {"path": "demo.py", "content": "print(1)\n"},
                {"path": "new.py", "content": "import demo\n"},
            ]
        )

    def turn(self, allow=True):
        t = worker.Turn(len(self.events) + 1)

        def handle(kind, **kw):
            self.events.append((kind, kw))
            if kind == "approval":
                t.decide(kw["ticket"], allow)
            if kind == "profile":
                self.mode.update(mode=kw["name"], grant=kw["ticket"])

        t.send = handle
        return t

    def ask(self, prompt, allow=True):
        return self.turn(allow).run_request(
            {"prompt": prompt, "workspace": str(self.root), "history": [], **self.mode}
        )

    def test_one_approval_for_batch_then_undo(self):
        self.assertIn("Saved", self.ask(self.batch))
        reviews = [d["details"] for k, d in self.events if k == "approval"]
        self.assertEqual(len(reviews), 1)
        self.assertIn("+print(1)", reviews[0])
        self.assertIn("+import demo", reviews[0])
        self.assertIn("denied", self.ask("/undo", False))
        self.assertTrue((self.root / "new.py").exists())
        self.assertIn("Restored", self.ask("/undo"))
        self.assertEqual(self.src.read_bytes(), self.old)
        self.assertFalse((self.root / "new.py").exists())
        self.assertIn("No saved", self.ask("/undo"))

    def test_one_undo_for_multiple_calls_in_turn(self):
        t = self.turn()
        t.root = str(self.root)
        for name, text in [("demo.py", "first"), ("demo.py", "second"), ("other.py", "hello")]:
            self.assertIn("result", t.tool("write_file", {"path": name, "content": text}))
        self.assertIn("Restored", self.ask("/undo"))
        self.assertEqual(self.src.read_bytes(), self.old)
        self.assertFalse((self.root / "other.py").exists())

    def test_undo_keeps_later_edits(self):
        self.ask(self.batch)
        self.src.write_text("newer work")
        self.assertIn("preserve", self.ask("/undo"))
        self.assertEqual(self.src.read_text(), "newer work")
        self.assertTrue((self.root / "new.py").exists())

    def test_rollback_on_partial_failure(self):
        write = checkpoints.write

        def failing(root, path, before, after):
            if path == "new.py":
                raise OSError("synthetic")
            write(root, path, before, after)

        with patch.object(checkpoints, "write", failing):
            self.assertIn("Reverted", self.ask(self.batch))
        self.assertEqual(self.src.read_bytes(), self.old)
        self.assertIn("No saved", self.ask("/undo"))

    def test_bad_batch_cannot_partially_apply(self):
        for name in ("demo.PY", "../outside", ".env", "missing/sub.py"):
            self.ask(self.batch.replace("new.py", name))
            self.assertEqual(self.src.read_bytes(), self.old)
        self.assertFalse(any(k == "approval" for k, d in self.events))

    def test_permissions_and_expiry(self):
        self.ask("/mode read-only")
        self.events.clear()
        self.assertIn("def hello", self.ask("/read demo.py", False))
        self.assertIn("Read-only", self.ask(self.batch))
        self.assertIn("Read-only", self.ask("/remember something"))
        self.assertFalse(any(k == "approval" for k, d in self.events))
        self.ask("/mode ask")
        self.assertIn("denied", self.ask(self.batch, False))
        self.ask("/mode trusted")
        self.assertIn("Saved", self.ask(self.batch, False))
        self.assertIn("denied", self.ask("/mcp", False))
        self.assertIn("denied", self.ask("/undo", False))
        self.root = self.root.parent / "second"
        self.root.mkdir()
        self.assertIn("expired", self.ask("/write leaked.txt\nbad"))
        self.assertFalse((self.root / "leaked.txt").exists())

    def test_missing_bank_is_empty(self):
        error = worker.HTTPError("http://127.0.0.1", 404, "bank not found", {}, None)
        with (
            patch.object(worker.runtime, "memory"),
            patch.object(worker.runtime, "request", side_effect=error),
        ):
            self.assertIn("No matching", self.ask("/recall sample"))
            self.assertIn("No matching", self.ask("/memories"))
            self.assertNotIn("No matching", self.ask("/remember sample"))

    def test_scoped_memory(self):
        with (
            patch.object(worker.runtime, "memory"),
            patch.object(worker.runtime, "request", return_value={"results": []}) as request,
        ):
            self.ask("/recall sample")
            a = request.call_args.args[0]
            self.ask("/recall sample")
            self.assertEqual(a, request.call_args.args[0])
            self.root = self.root.parent / "other"
            self.root.mkdir()
            self.ask("/recall sample")
            self.assertNotEqual(a, request.call_args.args[0])
            self.assertNotIn("private", a)

    def test_navigation(self):
        (self.root / "src.rs").write_text("pub struct Rocket;")
        (self.root / "web.ts").write_text("export function render() {}")
        (self.root / ".env").write_text("hello")
        self.assertIn("demo.py:1", self.ask("/search hello"))
        self.assertNotIn(".env", self.ask("/search hello"))
        self.assertIn("2      return 1", self.ask("/lines demo.py#2-2"))
        (self.root / "src").mkdir()
        (self.root / "src" / "module.py").write_text("def method(): pass")
        subtree = self.ask("/symbols in:src *")
        self.assertIn("src/module.py", subtree)
        self.assertNotIn("hello", subtree)
        self.assertNotIn("method", self.ask("/search in:.. method"))
        outline = self.ask("/symbols")
        for name in ("Rocket", "hello", "render"):
            self.assertIn(name, outline)
        self.src.write_text("import os\n")
        self.assertIn("F401", self.ask("/check demo.py"))
        self.src.write_text("def broken(")
        self.assertIn("Syntax error", self.ask("/check demo.py"))

    @unittest.skipUnless(os.getenv("OMNI_TEST_BUILD") == "1", "requires dedicated WSL2 guest")
    def test_real_build(self):
        (self.root / "Cargo.toml").write_text(
            '[package]\nname="sample"\nversion="0.1.0"\n[lib]\npath="lib.rs"\n'
        )
        (self.root / "lib.rs").write_text("#[test] fn it_works() { assert_eq!(2+2,4); }")
        (self.root / "package.json").write_text(
            json.dumps({"scripts": {"test": 'node -e "console.log(19)"'}})
        )
        (self.root / ".env").write_text("SECRET")
        with patch.dict(os.environ, {"PRIVATE_HOST_VALUE": "secret"}):
            result = self.ask(
                '/build set -e; test ! -e /mnt/c; test ! -e .env; test -z "$PRIVATE_HOST_VALUE"; echo transient > demo.py; ! python3 -c "import socket;socket.socket()"; cargo test --offline; npm test; pwsh -NoProfile -Command "Write-Output sandbox-ok"'
            )
        for expected in ("exit 0", "1 passed", "Operation not permitted", "sandbox-ok", "19"):
            self.assertIn(expected, result)
        self.assertEqual(self.src.read_bytes(), self.old)
        self.assertTrue(any(k == "output" for k, _ in self.events))
        self.assertIn("exit 7", self.ask("/build exit 7"))


if __name__ == "__main__":
    unittest.main()
