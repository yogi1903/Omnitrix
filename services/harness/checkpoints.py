"""Per-project undo journals. Never reset the user's Git index or unrelated files."""

import hashlib
import json
import os
import secrets
import sqlite3
from contextlib import closing

import local_runtime as runtime
import workspace_files as files

LIMIT = 12


def scope(root):
    identity = [os.path.normcase(str(root)), files.identity(root)]
    return hashlib.sha256(json.dumps(identity).encode()).hexdigest()[:32]


def database(root):
    folder = runtime.DATA / "checkpoints"
    folder.mkdir(parents=True, exist_ok=True)
    conn = sqlite3.connect(folder / (scope(root) + ".sqlite3"), timeout=2)
    conn.execute("CREATE TABLE IF NOT EXISTS turns (id TEXT UNIQUE, edits TEXT, pending INTEGER)")
    return conn


def previous(conn):
    row = conn.execute("SELECT id,edits,pending FROM turns ORDER BY rowid DESC LIMIT 1").fetchone()
    return (row[0], json.loads(row[1]), row[2]) if row else ("", {}, 0)


def current(root, name):
    try:
        return files.read(root, name)
    except FileNotFoundError:
        return None


def plan(root, edits):
    if not isinstance(edits, list) or not 1 <= len(edits) <= LIMIT:
        raise files.Denied("Supply 1–12 files with path and content.")
    changes = {}
    for edit in edits:
        if (
            not isinstance(edit, dict)
            or set(edit) != {"path", "content"}
            or not all(isinstance(s, str) for s in edit.values())
        ):
            raise files.Denied("Every edit needs a relative path and complete text content.")
        name = "/".join(files.parts(edit["path"]))
        if not name or name.casefold() in changes:
            raise files.Denied("Use different file names within one change.")
        before = current(root, name)
        expected, after, _ = files.prepare(root, name, edit["content"])
        if digest(before) != expected:
            raise files.Denied("Text changed while preparing review.")
        changes[name.casefold()] = [name, before, after]
    return changes


def preview(changes):
    patch = "".join(
        files.diff(path, before, after) or f"Empty file change · {path}\n"
        for path, before, after in changes.values()
    )
    if len(patch) > 48000 or patch.count("\n") > 1500:
        raise files.Denied("Edit is too large for a complete preview. Split it into smaller changes.")
    return patch


def reverse(root, changes, pending):
    result = {}
    for key, (path, before, after) in changes.items():
        content = current(root, path)
        if pending and content == before:
            continue
        if content != after:
            raise files.Denied(f"{path} changed after this turn. Undo stopped to preserve newer work.")
        result[key] = [path, after, before]
    return result


def undo_plan(root):
    with closing(database(root)) as conn:
        token, changes, pending = previous(conn)
    if not token:
        raise files.Denied("No saved edits to undo for this project.")
    return token, reverse(root, changes, pending)


def digest(value):
    return hashlib.sha256(value.encode()).digest() if value is not None else None


def write(root, path, before, after):
    if after is None:
        # Only a reviewed undo of a new file can reach this branch.
        with files.selected(root, path) as target:
            if before is None or files.content(target) != before:
                raise files.Denied("File changed since the preview.")
            target.unlink()
    else:
        files.apply(root, path, digest(before), after)


def persist(conn, token, changes, pending):
    with conn:
        if changes:
            conn.execute(
                "INSERT INTO turns VALUES(?,?,?) ON CONFLICT(id) DO UPDATE SET edits=excluded.edits,pending=excluded.pending",
                (token, json.dumps(changes), int(pending)),
            )
            conn.execute(
                "DELETE FROM turns WHERE rowid NOT IN (SELECT rowid FROM turns ORDER BY rowid DESC LIMIT 30)"
            )
        else:
            conn.execute("DELETE FROM turns WHERE id=?", (token,))


def apply(root, changes, turn, cancelled, undo=""):
    with closing(database(root)) as conn:
        last, original, pending = previous(conn)
        token = undo or turn or secrets.token_hex(16)
        if undo:
            if last != undo or reverse(root, original, pending) != changes:
                raise files.Denied("Checkpoint changed since review. Request undo again.")
            journal = original
        else:
            if pending:
                raise files.Denied("Recover the interrupted edit with /undo before editing again.")
            if last != token:
                original = {}
            journal = original.copy()
            for key, (path, before, after) in changes.items():
                if key in journal:
                    if journal[key][2] != before:
                        raise files.Denied("File changed outside this turn.")
                    before = journal[key][1]
                journal[key] = [path, before, after]
            # Keep the full reverse diff reviewable even when Hermes edits repeatedly.
            preview({key: [path, after, before] for key, (path, before, after) in journal.items()})
        for path, before, _ in changes.values():
            if current(root, path) != before:
                raise files.Denied(f"{path} changed since the preview. Review a fresh diff.")
        if cancelled.is_set():
            raise files.Denied("Cancelled.")
        persist(conn, token, journal, True)
        written = []
        try:
            for path, before, after in changes.values():
                if cancelled.is_set():
                    raise files.Denied("Cancelled.")
                write(root, path, before, after)
                written.append((path, after, before))
        except (OSError, ValueError) as exc:
            try:
                for args in reversed(written):
                    write(root, *args)
                persist(conn, token, original, pending)
            except (OSError, ValueError, sqlite3.Error) as recovery:
                raise files.Denied(
                    "Interrupted change. Inspect the affected paths and use /undo."
                ) from recovery
            raise files.Denied("Edit stopped. Reverted the files written by this operation.") from exc
        persist(conn, token, {} if undo else journal, False)
    names = ", ".join(row[0] for row in changes.values())
    return ("Restored " if undo else "Saved ") + (names or "checkpoint") + "."
