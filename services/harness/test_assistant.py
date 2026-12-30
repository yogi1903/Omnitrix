"""Personal workflows use a temporary data directory and no live external services."""

import os
import tempfile
import unittest
from datetime import datetime, timedelta
from pathlib import Path
from unittest.mock import patch

import assistant_tools as integrations
import organizer
import worker
from workspace_files import Denied


class PersonalTests(unittest.TestCase):
    def setUp(self):
        self.base = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(patch.object(worker.runtime, "DATA", self.base))
        self.reviews = []
        self.now = int(datetime(2026, 5, 4, 9).timestamp())

    def ask(self, prompt, allow=True, workspace=None):
        turn = worker.Turn(1)

        def respond(kind, **fields):
            if kind == "approval":
                self.reviews.append(fields)
                turn.decide(fields["ticket"], allow)

        turn.send = respond
        return turn.run_request({"prompt": prompt, "history": [], "workspace": workspace})

    def schedule(self, name, value):
        _, spec = organizer.plan(name, value, self.now)
        organizer.execute(name, spec)
        return spec["due"]

    def test_task_approval_and_completion(self):
        self.assertIn("denied", self.ask("/todo buy pears", False))
        self.assertNotIn("pears", self.ask("/tasks"))
        self.ask("/todo buy pears")
        self.assertIn("pears", self.ask("/tasks"))
        self.ask("/done 1")
        self.assertIn("buy pears", self.reviews[-1]["details"])
        self.assertFalse(organizer.dashboard()["tasks"])
        self.assertIn("buy pears", self.ask("/completed"))
        self.ask("/reopen 1")
        self.assertEqual(organizer.dashboard()["tasks"], [["1", "buy pears"]])

    def test_catchup_coalesces_and_recurs(self):
        due = self.schedule("remind", "weekdays 10:30 | plan")
        self.assertEqual(organizer.local(due), "2026-05-04 10:30")
        self.assertFalse(organizer.deliver(due - 1))
        self.assertFalse(organizer.dashboard()["inbox"])
        later = int(datetime(2026, 5, 8, 12).timestamp())
        organizer.deliver(later)
        organizer.deliver(later)
        board = organizer.dashboard()
        self.assertEqual(board["unread"], 1)
        self.assertEqual(board["jobs"][0][1], "2026-05-11 10:30")
        self.ask("/pause 1")
        self.assertEqual(organizer.dashboard()["jobs"][0][2], "paused")
        self.ask("/resume 1")
        self.assertEqual(organizer.dashboard()["jobs"][0][2], "active")
        self.ask("/cancel 1")
        self.assertEqual(organizer.dashboard()["jobs"], [])
        self.ask("/dismiss 1")
        self.assertEqual(organizer.dashboard()["unread"], 0)

    def test_routine_notifies_only_on_completion(self):
        due = self.schedule("schedule", "in 1m | test")
        item, _ = organizer.deliver(due)[0]
        self.assertEqual(organizer.dashboard()["unread"], 0)
        organizer.finish(item, "result of routine")
        self.assertEqual(organizer.dashboard()["unread"], 1)
        self.assertIn("result of routine", self.ask(f"/message {item}"))

    def test_schedule_claimed_once_across_restarts(self):
        due = self.schedule("schedule", "in 2h | a poem")
        self.assertEqual(due, self.now + 7200)
        self.assertEqual(organizer.deliver(due), [(1, "a poem")])
        organizer.recover()
        self.assertFalse(organizer.deliver(due))
        self.assertIn("Interrupted", self.ask("/inbox"))
        self.assertFalse(organizer.dashboard()["jobs"])

    def test_cron_and_invalid_time(self):
        self.schedule("schedule", "cron 0 9 * * 1 | Monday")
        self.assertEqual(organizer.dashboard()["jobs"][0][1], "2026-05-11 09:00")
        for value in [
            "in 0m | nope",
            "cron * * * * * | nope",
            "2020-01-01 00:00 | old",
            "tomorrow 24:00 | typo",
            "missing separator",
        ]:
            with self.subTest(value=value), self.assertRaises(Denied):
                organizer.plan("schedule", value, self.now)

    def test_dismiss_all_only_covers_reviewed_items(self):
        self.schedule("remind", "in 1m | one")
        self.schedule("remind", "in 2m | two")
        organizer.deliver(self.now + 60)
        _, spec = organizer.plan("dismiss", "all")
        organizer.deliver(self.now + 120)
        organizer.execute("dismiss", spec)
        self.assertEqual(organizer.dashboard()["inbox"][0][2], "two")

    def test_skills_review_without_command_dispatch(self):
        self.ask("/skill-save outline | Summarize {{input}}")
        self.assertEqual(organizer.dashboard()["skills"], ["outline"])
        with patch.object(worker.Turn, "chat", return_value="ok") as chat:
            self.ask("/use outline /todo evil", False)
            chat.assert_not_called()
            self.assertEqual(self.ask("/use outline /todo demo"), "ok")
            chat.assert_called_once_with("Summarize /todo demo", [])
        self.assertIn("Summarize /todo demo", self.reviews[-1]["details"])
        self.assertFalse(organizer.dashboard()["tasks"])
        self.ask("/skill-delete outline")
        self.assertIn("Unknown", self.ask("/use outline input"))

    def test_scope_and_denied_operations(self):
        self.assertIn("private chat", self.ask("/tasks", workspace=str(self.base)))
        self.assertFalse(self.reviews)
        with patch.object(worker.project, "child") as child:
            self.ask("/browse https://example.com/", False)
            self.ask("/feed https://example.com/feed", False)
            self.ask("/draft dev@example.org | Title | Body", False)
            child.assert_not_called()
        self.assertFalse((self.base / "Drafts").exists())
        self.assertIn("denied", self.ask("/schedule in 15m | hello", False))
        self.assertFalse(organizer.dashboard()["jobs"])

    def test_events_and_drafts(self):
        stamp = datetime.now().strftime("%Y-%m-%d 09:30")
        self.assertIn("Saved local", self.ask("/event " + stamp + " | 30 | Trial"))
        self.assertIn("Trial", self.ask("/agenda"))
        self.assertEqual(len(list((self.base / "Calendars").glob("*.ics"))), 1)
        self.assertIn("Unsent", self.ask("/draft dev@example.org | Topic | body"))
        saved = next((self.base / "Drafts").glob("*.eml")).read_bytes()
        self.assertIn(b"X-Unsent: 1", saved)
        self.assertIn(b"To: dev@example.org", saved)
        self.ask("/draft dev@example.org | Header\nCc: leak | body")
        self.assertEqual(len(list((self.base / "Drafts").glob("*.eml"))), 1)

    def test_recurring_calendar(self):
        today = datetime.now().date()
        start = (today - timedelta(days=1)).strftime("%Y%m%d")
        fixture = f"""BEGIN:VCALENDAR
VERSION:2.0
BEGIN:VEVENT
SUMMARY:Standup
UID:daily@demo
DTSTART;VALUE=DATE:{start}
RRULE:FREQ=DAILY;COUNT=3
END:VEVENT
END:VCALENDAR"""
        (self.base / "sample.ics").write_text(fixture)
        self.assertEqual(integrations.calendar(self.base, "agenda", "3").count("Standup"), 2)

    def test_feed_parse_in_memory(self):
        body = b'<rss version="2.0"><channel><item><title>Release</title><link>https://example.org/v1</link></item></channel></rss>'
        with patch.object(integrations, "fetch", return_value=("text/xml", body)):
            self.assertIn("Release", integrations.feed("https://example.org/feed"))

    def test_browser_constraints(self):
        for value in [
            "http://example.org",
            "file:///C:/demo",
            "https://a:b@example.com/",
            "https://localhost",
            "https://example.com:8000",
            "https://example.org\neval anything",
        ]:
            with self.subTest(value=value), self.assertRaises(Denied):
                integrations.workflow(value)
        with (
            patch.object(
                integrations.socket, "getaddrinfo", return_value=[(0, 0, 0, "", ("127.0.0.1", 443))]
            ),
            self.assertRaises(Denied),
        ):
            integrations.fetch("https://example.org", "example.org")
        with self.assertRaises(Denied):
            integrations.fetch("https://other.example.org", "example.org")

    @unittest.skipUnless(os.getenv("OMNI_TEST_BROWSER") == "1", "requires local Playwright shell")
    def test_browser_automation_without_network(self):
        page = b"""<html><input id="fruit"><button onclick="document.querySelector('h1').innerText=document.querySelector('input').value">Set</button><h1>Heading</h1></html>"""
        with patch.object(integrations, "fetch", return_value=("text/html", page)):
            result = integrations.browse(
                "https://example.org/\nfill #fruit | kiwi\nclick button\nwait h1\nread h1"
            )
        self.assertIn("kiwi", result)


if __name__ == "__main__":
    unittest.main()
