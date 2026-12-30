"""User-local agenda, scheduled work, inbox and plain-text skill templates."""

import re
import sqlite3
import time
from contextlib import contextmanager
from datetime import datetime, timedelta

import local_runtime as runtime
from workspace_files import Denied

SCHEMA = """
CREATE TABLE IF NOT EXISTS todos(id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, done INTEGER DEFAULT 0);
CREATE TABLE IF NOT EXISTS skills(name TEXT PRIMARY KEY, body TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS jobs(id INTEGER PRIMARY KEY AUTOINCREMENT, kind TEXT, body TEXT, pattern TEXT, due INTEGER, state TEXT);
CREATE TABLE IF NOT EXISTS inbox(id INTEGER PRIMARY KEY AUTOINCREMENT, job INTEGER, stamp INTEGER, body TEXT, unread INTEGER DEFAULT 1, pending INTEGER DEFAULT 0);
CREATE INDEX IF NOT EXISTS next_job ON jobs(state,due);
"""
DESCRIPTIONS = {
    "todo": ("Add an item to the personal task list.", "text"),
    "tasks": ("List open personal tasks.", None),
    "done": ("Mark one personal task complete by numeric ID.", "id"),
    "remind": (
        "Create a reminder. Format: in 15m | text, YYYY-MM-DD HH:MM | text, daily HH:MM | text, or weekdays HH:MM | text. Local time.",
        "request",
    ),
    "schedule": (
        "Schedule a local Hermes prompt with no tools or history. Use daily HH:MM | prompt, in 30m | prompt or YYYY-MM-DD HH:MM | prompt.",
        "request",
    ),
    "jobs": ("Show reminders and scheduled prompts.", None),
    "cancel": ("Cancel a scheduled reminder or routine by numeric ID.", "id"),
    "inbox": ("Read recent personal reminders and scheduled results.", None),
    "notes": ("Find lines in your Omnitrix notes. Use * for recent notes.", "query"),
}
MANUAL = {
    "message": ("Read one full local inbox entry.", "id"),
    "reopen": ("Reopen a completed task.", "id"),
    "completed": ("Show completed tasks.", None),
    "dismiss": ("Mark an inbox entry as read. Use all to acknowledge all current entries.", "id"),
    "pause": ("Pause a recurring schedule.", "id"),
    "resume": ("Resume a recurring schedule.", "id"),
    "skills": ("List personal skill templates.", None),
    "skill-save": (
        "Save or update a personal text template. The placeholder {{input}} accepts your input.",
        "template",
    ),
    "skill-delete": ("Remove a saved personal template.", "name"),
    "use": ("Run this saved prompt through Hermes. Tool calls still require approval.", "request"),
}


def path():
    return runtime.DATA / "assistant.sqlite3"


@contextmanager
def db():
    runtime.DATA.mkdir(parents=True, exist_ok=True)
    conn = sqlite3.connect(path(), timeout=4)
    conn.row_factory = sqlite3.Row
    try:
        conn.executescript(SCHEMA)
        with conn:
            yield conn
    finally:
        conn.close()


def local(stamp):
    return datetime.fromtimestamp(stamp).strftime("%Y-%m-%d %H:%M")


def following(pattern, now):
    from croniter import croniter

    try:
        when = croniter(pattern, datetime.fromtimestamp(now), max_years_between_matches=5).get_next(
            datetime
        )
        return int(when.timestamp())
    except (ValueError, KeyError, OverflowError) as exc:
        raise Denied("Use a valid five-field cron expression in local time.") from exc


def timing(label, now):
    label = label.strip().lower()
    match = re.fullmatch(r"in ([1-9]\d{0,4})([mhd])", label)
    if match:
        return "", now + int(match[1]) * {"m": 60, "h": 3600, "d": 86400}[match[2]]
    match = re.fullmatch(r"(daily|weekdays|tomorrow|today) ([01]\d|2[0-3]):([0-5]\d)", label)
    if match:
        if match[1] in ("tomorrow", "today"):
            date = datetime.fromtimestamp(now).date() + timedelta(days=int(match[1] == "tomorrow"))
            label = f"{date} {match[2]}:{match[3]}"
        else:
            label = f"cron {int(match[3])} {int(match[2])} * * " + (
                "1-5" if match[1] == "weekdays" else "*"
            )
    if label.startswith("cron "):
        pattern = label[5:]
        if len(pattern.split()) != 5 or len(pattern) > 100 or not re.fullmatch(r"[\d ,*/-]+", pattern):
            raise Denied("Use five numeric cron fields.")
        return pattern, following(pattern, now)
    try:
        moment = datetime.strptime(label, "%Y-%m-%d %H:%M")
        due = int(moment.timestamp())
    except (ValueError, OverflowError, OSError) as exc:
        raise Denied(
            "Use in 15m, tomorrow 09:00, daily 08:00, weekdays 17:30 or YYYY-MM-DD HH:MM, then | and the message."
        ) from exc
    if due <= now or datetime.fromtimestamp(due) != moment:
        raise Denied("Choose a future local time that exists.")
    return "", due


def parts(value):
    label, _, body = value.partition("|")
    if not body.strip() or not label.strip():
        raise Denied("Separate the two parts with | and include the full text.")
    return label.strip(), body.strip()


def plan(name, value, now=None):
    now = int(time.time()) if now is None else now
    detail = (DESCRIPTIONS | MANUAL)[name][0] + "\n\n" + value
    data = {"value": value}
    if name in ("remind", "schedule"):
        label, body = parts(value)
        pattern, due = timing(label, now)
        if name == "schedule" and pattern and following(pattern, due) - due < 900:
            raise Denied("Schedule Hermes at least 15 minutes apart.")
        data.update(body=body, pattern=pattern, due=due)
        detail += f"\n\nNext run · {local(due)} local · " + (pattern or "once")
        detail += "\nRuns while Omnitrix is open. One missed run is delivered on return."
        if name == "schedule":
            detail += "\nStarts the local model unattended. The result stays in your inbox."
    elif name in ("done", "reopen", "pause", "resume", "cancel", "dismiss"):
        if name == "dismiss" and value == "all":
            with db() as c:
                data["through"] = c.execute("SELECT coalesce(max(id),0) FROM inbox").fetchone()[0]
        else:
            if not re.fullmatch("[1-9][0-9]{0,12}", value):
                raise Denied("Enter a numeric ID from the matching list.")
            query = (
                "SELECT title FROM todos WHERE id=?"
                if name in ("done", "reopen")
                else "SELECT body FROM inbox WHERE id=?"
                if name == "dismiss"
                else "SELECT body FROM jobs WHERE id=?"
            )
            with db() as c:
                row = c.execute(query, (value,)).fetchone()
            if not row:
                raise Denied("Unknown ID.")
            detail += "\n" + row[0]
    elif name in ("skill-save", "skill-delete", "use"):
        if name == "skill-save":
            key, body = parts(value)
            data["body"] = body
        else:
            key, _, argument = value.partition(" ")
        if not re.fullmatch("[a-z0-9][a-z0-9_-]{0,47}", key):
            raise Denied("Use a short lowercase skill name with letters, digits, _ or -.")
        data["key"] = key
        with db() as c:
            row = c.execute("SELECT body FROM skills WHERE name=?", (key,)).fetchone()
        if name != "skill-save" and not row:
            raise Denied("Unknown skill. Use /skills to see saved names.")
        if name == "use":
            if "{{input}}" in row[0] and not argument.strip():
                raise Denied("Include the input after the skill name.")
            data["prompt"] = (
                row[0].replace("{{input}}", argument)
                if "{{input}}" in row[0]
                else row[0] + "\n" + argument
            )
            detail += "\n\n" + data["prompt"]
        elif row:
            detail += "\n\nPrevious template\n" + row[0]
    return detail, data


def listing(c, name):
    if name in ("tasks", "completed"):
        rows = c.execute(
            "SELECT id,title FROM todos WHERE done=? ORDER BY id DESC LIMIT 100",
            (int(name == "completed"),),
        )
        return [f"#{r[0]}  {r[1]}" for r in rows]
    if name == "jobs":
        return [
            f"#{r['id']}  {local(r['due'])} · {r['state']} · {r['pattern'] or 'once'} · {r['kind']}\n{r['body']}"
            for r in c.execute(
                "SELECT * FROM jobs WHERE state IN ('active','paused') ORDER BY due LIMIT 100"
            )
        ]
    if name == "inbox":
        return [
            f"#{r['id']}  {local(r['stamp'])} · {'New' if r['unread'] else 'Read'}\n{r['body']}"
            for r in c.execute("SELECT * FROM inbox ORDER BY unread DESC,id DESC LIMIT 50")
        ]
    return [
        f"{r[0]}  ·  {r[1][:130]}"
        for r in c.execute("SELECT name,body FROM skills ORDER BY name LIMIT 100")
    ]


def execute(name, data):
    value = data["value"]
    if name == "message":
        with db() as c:
            row = c.execute("SELECT body FROM inbox WHERE id=?", (value,)).fetchone()
            if not row:
                raise Denied("Unknown inbox entry.")
            return row[0]
    if name == "notes":
        source = runtime.DATA / "notes.txt"
        if not source.is_file():
            return "No notes yet."
        with source.open("rb") as stream:
            stream.seek(max(0, source.stat().st_size - 512000))
            lines = stream.read(512000).decode("utf8", "replace").splitlines()
        return (
            "\n".join(
                [line for line in lines if value == "*" or value.casefold() in line.casefold()][-50:]
            )
            or "No matching notes."
        )
    if name == "use":
        return data["prompt"]
    with db() as c:
        if name in ("tasks", "jobs", "inbox", "skills", "completed"):
            return "\n\n".join(listing(c, name)) or f"No {name} entries."
        if name == "todo":
            ident = c.execute("INSERT INTO todos(title) VALUES(?)", (value,)).lastrowid
            return f"Added task #{ident} · {value}"
        if name in ("schedule", "remind"):
            ident = c.execute(
                "INSERT INTO jobs(kind,body,pattern,due,state) VALUES(?,?,?,?,'active')",
                (name, data["body"], data["pattern"], data["due"]),
            ).lastrowid
            return f"Scheduled #{ident} · {local(data['due'])} local · {data['pattern'] or 'once'}\n{data['body']}"
        if name in ("done", "reopen"):
            c.execute("UPDATE todos SET done=? WHERE id=?", (int(name == "done"), value))
        elif name == "dismiss":
            if value == "all":
                c.execute("UPDATE inbox SET unread=0 WHERE id<=?", (data["through"],))
            else:
                c.execute("UPDATE inbox SET unread=0 WHERE id=?", (value,))
        elif name == "skill-save":
            c.execute("INSERT OR REPLACE INTO skills VALUES(?,?)", (data["key"], data["body"]))
            return "Saved. Invoke with /use " + data["key"] + " followed by input."
        elif name == "skill-delete":
            c.execute("DELETE FROM skills WHERE name=?", (data["key"],))
        elif name in ("cancel", "pause", "resume"):
            row = c.execute("SELECT pattern,state FROM jobs WHERE id=?", (value,)).fetchone()
            if not row or row["state"] not in ("active", "paused"):
                raise Denied("This job is no longer active.")
            if name == "cancel":
                c.execute("UPDATE jobs SET state='cancelled' WHERE id=?", (value,))
            elif not row["pattern"]:
                raise Denied("Only recurring jobs can be paused and resumed.")
            elif name == "pause":
                c.execute("UPDATE jobs SET state='paused' WHERE id=?", (value,))
            else:
                c.execute(
                    "UPDATE jobs SET state='active',due=? WHERE id=?",
                    (following(row["pattern"], int(time.time())), value),
                )
        else:
            raise Denied("Unknown assistant command.")
    label = {
        "done": "Completed task",
        "reopen": "Reopened task",
        "dismiss": "Marked read",
        "pause": "Paused schedule",
        "resume": "Resumed schedule",
        "cancel": "Cancelled schedule",
        "skill-delete": "Removed skill",
    }[name]
    return f"{label} · {value}"


def deliver(now=None):
    """Claim and advance each due job in the same transaction as its inbox insert."""
    now = int(time.time()) if now is None else now
    pending = []
    with db() as c:
        c.execute("BEGIN IMMEDIATE")
        for r in c.execute(
            "SELECT * FROM jobs WHERE state='active' AND due<=? ORDER BY due LIMIT 10", (now,)
        ).fetchall():
            due = r["due"]
            state = "finished"
            if r["pattern"]:
                minimum = 899 if r["kind"] == "schedule" else 0
                due = following(r["pattern"], max(now, due + minimum))
                state = "active"
            c.execute("UPDATE jobs SET due=?,state=? WHERE id=?", (due, state, r["id"]))
            text = r["body"] if r["kind"] == "remind" else "Routine queued · " + r["body"]
            item = c.execute(
                "INSERT INTO inbox(job,stamp,body,pending,unread) VALUES(?,?,?,?,?)",
                (r["id"], now, text, int(r["kind"] == "schedule"), int(r["kind"] == "remind")),
            ).lastrowid
            if r["kind"] == "schedule":
                pending.append((item, r["body"]))
    return pending


def finish(item, body):
    with db() as c:
        c.execute("UPDATE inbox SET body=?,unread=1,pending=0 WHERE id=?", (body[:16000], item))


def dashboard():
    with db() as c:
        return {
            "unread": c.execute("SELECT count(*) FROM inbox WHERE unread").fetchone()[0],
            "inbox": [
                [str(r[0]), local(r[1]), r[2][:400]]
                for r in c.execute(
                    "SELECT id,stamp,body FROM inbox WHERE unread ORDER BY id DESC LIMIT 12"
                )
            ],
            "tasks": [
                [str(r[0]), r[1][:200]]
                for r in c.execute("SELECT id,title FROM todos WHERE done=0 ORDER BY id DESC LIMIT 24")
            ],
            "jobs": [
                [str(r[0]), local(r[1]), r[2] if r[4] else "once", r[3][:200]]
                for r in c.execute(
                    "SELECT id,due,state,body,pattern FROM jobs WHERE state IN ('active','paused') ORDER BY due LIMIT 16"
                )
            ],
            "skills": [r[0] for r in c.execute("SELECT name FROM skills ORDER BY name LIMIT 100")],
        }


def recover():
    with db() as c:
        c.execute(
            "UPDATE inbox SET pending=0,unread=1,body='Interrupted before completion · '||body WHERE pending=1"
        )


def next_delay():
    with db() as c:
        due = c.execute("SELECT min(due) FROM jobs WHERE state='active'").fetchone()[0]
        return max(0.25, min(30, due - time.time())) if due else None
