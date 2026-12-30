"""Bind each reviewed project action to its original workspace, input and executable."""

import json
import os
import subprocess
from pathlib import Path

import checkpoints
import local_runtime as runtime
import workspace_files as files

MANUAL = {"undo": ("Restore all files changed in the last project edit turn.", None)}
TOOLS = {
    "build": (
        "Run real offline Linux Bash in a disposable copy. Supports cargo test, python3, npm, pwsh and rg. Changes discarded.",
        "command",
    ),
    "edit_files": (
        "Submit 1–12 complete file replacements as a JSON string array of objects with path and content. Existing folders only.",
        "edits",
    ),
    "search": (
        "Find literal text in the project. Returns file and line locations. Prefix with in:src to limit to a subtree.",
        "query",
    ),
    "symbols": (
        "Find code definitions by name. Use * for the project outline or in:src * for a subtree.",
        "query",
    ),
    "slice": ("Read numbered lines, e.g. src/main.rs#20-45. At most 200 lines.", "range"),
    "diagnostics": ("Check one source file for syntax errors and Python lint.", "path"),
    "list_files": ("List one project directory. Use . for the root.", "path"),
    "read_file": ("Read one small UTF-8 project file by relative path.", "path"),
    "write_file": ("Create or replace a small UTF-8 project file. Supply all contents.", "path"),
    "terminal": (
        "Run Bashkit on a temporary text snapshot of this project. No host shell, network or persisted changes.",
        "command",
    ),
    "git_diff": (
        "Show Git text changes. Use . for tracked changes, a path for one file, or --cached for staged changes.",
        "spec",
    ),
    "mcp": (
        "List or invoke MCP tools. Use 'workspace' for discovery or 'workspace read_file {\"path\":\"README.md\"}' to call.",
        "request",
    ),
}

COMMANDS = {
    "/edit": "edit_files",
    "/build": "build",
    "/search": "search",
    "/symbols": "symbols",
    "/lines": "slice",
    "/check": "diagnostics",
    "/ls": "list_files",
    "/read": "read_file",
    "/write": "write_file",
    "/run": "terminal",
    "/diff": "git_diff",
    "/mcp": "mcp",
}


def fenced(text, language="text"):
    # Tool output is data. Fence even Markdown files, hostile backticks and HTML.
    import re

    text = text.replace("\r\n", "\n")
    fence = "~" * max(3, 1 + max(map(len, re.findall(r"~+", text)), default=0))
    return f"{fence}{language}\n{text.rstrip(chr(10))}\n{fence}"


def mcp_target(value):
    tokens = value.split(None, 2)
    server = tokens[0]
    tool = tokens[1] if len(tokens) > 1 else ""
    try:
        args = json.loads(tokens[2]) if len(tokens) > 2 else {}
    except ValueError as exc:
        raise files.Denied("MCP arguments must be a JSON object.") from exc
    if not isinstance(args, dict):
        raise files.Denied("MCP arguments must be an object.")
    if server == "workspace":
        return [server, tool, args], None
    try:
        cfg = json.loads((runtime.DATA / "mcp_servers.json").read_text(encoding="utf-8-sig"))[server]
        program = Path(cfg["command"])
        argv = cfg.get("args", [])
        if (
            not program.is_absolute()
            or str(program).startswith("\\\\")
            or program.suffix.lower() != ".exe"
            or not program.is_file()
            or not isinstance(argv, list)
            or not all(isinstance(s, str) for s in argv)
        ):
            raise ValueError()
    except (OSError, KeyError, ValueError, TypeError) as exc:
        raise files.Denied(
            "Configure a trusted absolute .exe and argument list in mcp_servers.json first."
        ) from exc
    return [server, tool, args], [str(program), argv]


def prepare(root_value, name, args):
    root = files.root_dir(root_value)
    description, field = (TOOLS | MANUAL)[name]
    value = args.get(field, "")
    spec = {"root": str(root), "identity": files.identity(root), "name": name, "value": value}
    detail = f"{root}\n{description}\n\n{value}"
    if name in ("write_file", "edit_files", "undo"):
        if name == "undo":
            spec["undo"], changes = checkpoints.undo_plan(root)
        else:
            try:
                edits = [args] if name == "write_file" else json.loads(value)
            except (ValueError, RecursionError) as exc:
                raise files.Denied('Use /edit [{"path":"file.txt","content":"new text"}]') from exc
            changes = checkpoints.plan(root, edits)
        spec["changes"] = changes
        heading = "Undo last edit turn" if name == "undo" else "Review the entire change"
        detail = f"{root}\n{heading} · {len(changes)} file(s)\n\n" + checkpoints.preview(changes)
    elif name == "mcp":
        target, launch = mcp_target(value)
        spec.update(target=target, launch=launch)
        if launch:
            detail = (
                "EXTERNAL PROGRAM · Runs with your Windows account's permissions.\n"
                + json.dumps(launch, ensure_ascii=False)
                + "\n"
                + detail
            )
    return detail, spec


def execute(spec, cancelled, turn=None, progress=lambda _: None):
    root = files.reviewed_root(spec)
    name, value = spec["name"], spec["value"]
    if cancelled.is_set():
        raise files.Denied("Cancelled.")
    if name == "read_file":
        result = files.bounded(files.read(root, value))
    elif name == "list_files":
        result = files.listing(root, value)
    elif "changes" in spec:
        result = checkpoints.apply(root, spec["changes"], turn, cancelled, spec.get("undo", ""))
    elif name == "build":
        import build

        result = build.execute(root, value, cancelled, progress)
    else:
        if name == "git_diff" and value == ".":
            spec["value"] = ""
        result = child(spec, cancelled)
    return {"result": result or "[empty result]"}


def child(spec, cancelled):
    python = runtime.BIN / "workspace-env" / "Scripts" / "python.exe"
    if not python.is_file():
        raise files.Denied("Run scripts/setup-local.ps1 to install workspace tools.")
    env = {
        key: os.environ[key]
        for key in (
            "SystemRoot",
            "WINDIR",
            "TEMP",
            "TMP",
            "USERPROFILE",
            "APPDATA",
            "LOCALAPPDATA",
            "SYSTEMDRIVE",
        )
        if key in os.environ
    }
    env.update(PYTHONUTF8="1", PYTHONNOUSERSITE="1")
    data = json.dumps(spec).encode() + b"\n"
    with subprocess.Popen(
        [python, Path(__file__).with_name("project_ops.py")],
        cwd=Path(__file__).parent,
        env=env,
        creationflags=subprocess.CREATE_NO_WINDOW,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    ) as process:
        for _ in range(180 if spec["name"] == "browse" else 120 if spec["name"] == "mcp" else 60):
            if cancelled.is_set():
                break
            try:
                output, _ = process.communicate(data, timeout=0.25)
                if process.returncode or not output:
                    raise files.Denied("Workspace tool stopped without returning output.")
                response = json.loads(output)
                if "error" in response:
                    raise files.Denied(response["error"])
                return response["result"]
            except subprocess.TimeoutExpired:
                data = None
        process.kill()
        process.communicate()
        raise files.Denied("Tool stopped or timed out. Verify pending external effects.")
