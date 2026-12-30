"""Offline checks. No service or model access."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import worker


class ApprovalTests(unittest.TestCase):
    def setUp(self):
        self.turn = worker.Turn(17)

    @patch("worker.perform")
    def test_approval_is_bound_to_exact_request_and_consumed(self, perform):
        perform.return_value = {"result": "ok"}
        tickets = []

        def respond(kind, **fields):
            if kind == "approval":
                tickets.append(fields["ticket"])
                self.turn.decide(tickets[0], True)
                self.turn.decide(tickets[-1], False)

        self.turn.send = respond
        self.assertEqual(self.turn.tool("remember", {"text": "one"}), {"result": "ok"})
        self.assertIn("error", self.turn.tool("remember", {"text": "two"}))
        self.assertEqual(len(set(tickets)), 2)
        perform.assert_called_once_with("remember", "one", "")

    @patch("worker.perform")
    def test_denial_stop_invalid_and_unknown_tools_have_no_effect(self, perform):
        self.turn.send = lambda kind, **f: self.turn.decide(f.get("ticket"), "yes")
        self.assertIn("error", self.turn.tool("save_note", {"text": "private"}))
        self.assertIn("error", self.turn.tool("terminal", {"command": "anything"}))
        self.assertIn("error", self.turn.tool("recall", {"query": "q", "bank": "other"}))
        self.turn.stop()
        self.assertIn("error", self.turn.tool("remember", {"text": "do not save"}))
        perform.assert_not_called()

    @patch("worker.runtime.memory")
    @patch("worker.runtime.request")
    def test_memory_never_accepts_a_model_supplied_destination(self, request, start):
        request.return_value = {"success": True}
        worker.perform("remember", "one")
        request.assert_called_once_with(
            "http://127.0.0.1:18472/v1/default/banks/omnitrix-private/memories",
            {"items": [{"content": "one"}], "async": False})
        request.return_value = {"results": [{"text": "one"}]}
        self.assertIn("one", worker.perform("recall", "anything")["result"])


class TransportTests(unittest.TestCase):
    def test_two_commands_one_worker(self):
        with tempfile.TemporaryDirectory() as root:
            with subprocess.Popen([sys.executable, "-u", worker.__file__],
                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                    env={**os.environ, "OMNI_DATA":root}, text=True, encoding="utf-8") as proc:
                for run in [1,2]:
                    print(json.dumps(dict(kind="turn",run=run,prompt="/time",history=[])),
                          file=proc.stdin,flush=True)
                    event=json.loads(proc.stdout.readline())
                    self.assertEqual(event["kind"], "approval")
                    self.assertEqual(event["run"], run)
                    print(json.dumps(dict(kind="decide",run=run,ticket=event["ticket"],allow=run==1)),
                          file=proc.stdin,flush=True)
                    self.assertEqual(json.loads(proc.stdout.readline())["kind"],"status")
                    answer=json.loads(proc.stdout.readline())
                    self.assertEqual(answer["kind"],"done")
                    self.assertEqual("denied" in answer["text"], run == 2)
                proc.stdin.close()
                self.assertEqual(proc.wait(timeout=10),0)


if __name__ == "__main__":
    unittest.main()
