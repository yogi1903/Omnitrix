"""Run with the separate workspace-env Python on Windows."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import worker
import workspace_files as files


class WorkspaceTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.parent = Path(tmp.name)
        self.enterContext(patch.object(worker.runtime, "DATA", self.parent / "profile"))
        self.root = self.parent / "selected project"
        self.root.mkdir()
        self.file = self.root / "sample.txt"
        self.file.write_bytes(b"old\r\nkeep\r\n")
        (self.parent / "outside").write_text("outside")
        (self.root / ".env").write_text("never expose")
        self.turn = worker.Turn(1)
        self.requests = []
        self.allow = False

        def respond(kind, **fields):
            if kind == "approval":
                self.requests.append(fields)
                self.turn.decide(fields["ticket"], self.allow)

        self.turn.send = respond

    def ask(self, prompt):
        return self.turn.run_request({"workspace": str(self.root), "prompt": prompt, "history": []})

    def test_denied_write_shows_patch_and_does_not_change_file(self):
        answer = self.ask("/write sample.txt\nnew\nkeep\n")
        self.assertIn("denied", answer)
        self.assertIn("-old", self.requests[-1]["details"])
        self.assertIn("+new", self.requests[-1]["details"])
        self.assertEqual(self.file.read_bytes(), b"old\r\nkeep\r\n")
        self.allow = True
        self.ask("/write sample.txt\nnew\nkeep\n")
        self.assertEqual(self.file.read_bytes(), b"new\r\nkeep\r\n")
        self.ask("/write fresh.txt\nनमस्ते")
        self.assertIn("नमस्ते", self.ask("/read fresh.txt"))

    def test_folder_and_create_races(self):
        import project

        _, spec = project.prepare(self.root, "read_file", {"path": "sample.txt"})
        self.root.rename(self.parent / "original")
        self.root.mkdir()
        with self.assertRaises(files.Denied):
            project.execute(spec, self.turn.cancelled)
        expected, text, _ = files.prepare(self.root, "new.txt", "mine")
        (self.root / "new.txt").write_text("theirs")
        with self.assertRaises(FileExistsError):
            files.apply(self.root, "new.txt", expected, text)
        self.assertEqual((self.root / "new.txt").read_text(), "theirs")

    def test_empty_terminal(self):
        self.allow = True
        self.file.unlink()
        self.assertIn("/work", self.ask("/run pwd"))

    def test_stale_write_cannot_replace_changed_text(self):
        expected, text, _ = files.prepare(self.root, "sample.txt", "replacement")
        self.file.write_text("someone else")
        with self.assertRaises(files.Denied):
            files.apply(self.root, "sample.txt", expected, text)
        self.assertEqual(self.file.read_text(), "someone else")

    def test_rejects_escape_and_special_windows_names(self):
        for path in [
            "../outside",
            r"..\outside",
            r"C:\outside",
            r"\\host\share",
            "/root",
            ".git/config",
            ".env",
            "sample.txt:stream",
            "a/.ssh/key",
            "a/../outside",
            "COM1.txt",
            "a./outside",
            "TEST~1/foo",
            "secrets.json",
            "cert.pem",
            "mcp_servers.json",
        ]:
            with self.subTest(path=path), self.assertRaises(files.Denied):
                files.read(self.root, path)
        os.link(self.parent / "outside", self.root / "hard")
        with self.assertRaises(files.Denied):
            files.read(self.root, "hard")
        self.assertNotIn(".env", files.listing(self.root))

    def test_terminal_is_ephemeral_and_has_no_env_or_network(self):
        self.allow = True
        with patch.dict(os.environ, {"OMNI_TEST_SECRET": "private_value"}):
            answer = self.ask(
                '/run cat sample.txt | head -n1; echo changed > sample.txt; cat sample.txt; echo "$OMNI_TEST_SECRET"; cat .env; curl https://example.invalid'
            )
        self.assertIn("old", answer)
        self.assertIn("changed", answer)
        self.assertNotIn("private_value", answer)
        self.assertNotIn("never expose", answer)
        self.assertIn("network", answer.lower())
        self.assertEqual(self.file.read_bytes(), b"old\r\nkeep\r\n")

    def test_git_index_and_worktree_are_distinct(self):
        self.allow = True

        def git(*args):
            subprocess.run(
                ["git", "-c", "core.autocrlf=false", *args],
                cwd=self.root,
                check=True,
                capture_output=True,
            )

        git("init", "-q")
        git("add", "sample.txt")
        git(
            "-c",
            "user.name=Omni tests",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--no-verify",
            "-qm",
            "fixture",
        )
        self.file.write_bytes(b"indexed\nkeep\n")
        git("add", "sample.txt")
        self.file.write_bytes(b"working\r\nkeep\r\n")
        staged = self.ask("/diff --cached")
        self.assertIn("-old", staged)
        self.assertIn("+indexed", staged)
        current = self.ask("/diff")
        self.assertIn("-indexed", current)
        self.assertIn("+working", current)
        self.assertNotIn("+keep", current)

    def test_mcp_stdio_and_server_scope(self):
        self.allow = True
        self.assertIn("read_file", self.ask("/mcp"))
        self.assertIn("keep", self.ask('/mcp workspace read_file {"path":"sample.txt"}'))
        self.assertNotIn("outside", self.ask('/mcp workspace read_file {"path":"../outside"}'))
        self.assertIn("Configure", self.ask("/mcp unconfigured"))
        self.assertIn("JSON", self.ask("/mcp workspace list_files invalid"))

    def test_no_workspace_or_custom_executable_from_model(self):
        self.assertIn("Ctrl+O", self.turn.run_request({"prompt": "/ls"}))
        self.assertIn("error", self.turn.tool("terminal", {"command": "ls", "root": "elsewhere"}))
        self.assertEqual(self.requests, [])


if __name__ == "__main__":
    unittest.main()
