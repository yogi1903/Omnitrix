"""Short-lived tool process in the workspace-env venv. Never launch a host shell."""

import asyncio
import json
import os
import stat
import sys
from pathlib import Path

import workspace_files as files


def limit_worker(kind):
    """The only job handle belongs to this process. Kill descendants on exit."""
    import win32api
    import win32job

    job = win32job.CreateJobObject(None, "")
    info = win32job.QueryInformationJobObject(job, win32job.JobObjectExtendedLimitInformation)
    limits = info["BasicLimitInformation"]
    limits["LimitFlags"] |= win32job.JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
    if kind not in ("mcp", "browse"):
        limits["LimitFlags"] |= (
            win32job.JOB_OBJECT_LIMIT_ACTIVE_PROCESS | win32job.JOB_OBJECT_LIMIT_PROCESS_MEMORY
        )
        limits["ActiveProcessLimit"] = 2 if kind == "diagnostics" else 1
        info["ProcessMemoryLimit"] = 512 * 1024 * 1024
    win32job.SetInformationJobObject(job, win32job.JobObjectExtendedLimitInformation, info)
    win32job.AssignProcessToJobObject(job, win32api.GetCurrentProcess())
    return job


def terminal(root, command):
    from bashkit import Bash, ExecutionProfile

    tree, partial = files.snapshot(root)
    shell = Bash(
        profile=ExecutionProfile.Hardened,
        cwd="/work",
        files=tree,
        network={"allow": []},
        max_commands=1500,
        max_loop_iterations=500,
        max_total_loop_iterations=2000,
        max_memory=64 * 1024 * 1024,
        max_input_bytes=8192,
        timeout_seconds=5,
    )
    result = shell.execute_sync(command)
    note = " · partial snapshot" if partial else ""
    text = result.stdout + ("\n" + result.stderr if result.stderr else "")
    if result.error:
        text += "\n" + str(result.error)
    return f"Virtual /work · exit {result.exit_code}{note}\n" + files.bounded(text)


def check_git(meta):
    if not meta.is_dir():
        raise files.Denied("Choose the root of a Git checkout with a local .git directory.")
    files.regular(meta, directory=True)
    # Avoid native Git config, external filters, hooks, linked worktrees and alternate stores.
    for item in ("commondir", "objects/info/alternates", "objects/info/http-alternates"):
        if os.path.lexists(meta / item):
            raise files.Denied("Linked Git stores are not supported.")
    for name in ("HEAD", "packed-refs", "index", "refs", "objects"):
        path = meta / name
        if not os.path.lexists(path):
            continue
        files.regular(path, directory=path.is_dir())
        if path.is_dir():
            for base, dirs, names in os.walk(path):
                for d in dirs:
                    files.regular(Path(base) / d, directory=True)
                for f in names:
                    files.regular(Path(base) / f)


def git_diff(root, spec):
    from dulwich.index import Index
    from dulwich.object_store import DiskObjectStore, iter_tree_contents
    from dulwich.refs import DiskRefsContainer

    staged = spec == "--cached" or spec.startswith("--cached ")
    name = spec.removeprefix("--cached").strip() if staged else spec.strip()
    if name:
        name = "/".join(files.parts(name))
    meta = root / ".git"
    check_git(meta)
    index = Index(meta / "index") if (meta / "index").exists() else {}
    indexed = {p: index[p].sha for p in index if stat.S_ISREG(getattr(index[p], "mode", 0))}
    head = {}
    store = DiskObjectStore(meta / "objects", alternates=[], loose_object_size_limit=16 * 1024 * 1024)
    try:
        if staged:
            refs = DiskRefsContainer(meta)
            if b"HEAD" in refs:
                tree = store[refs[b"HEAD"]].tree
                head = {
                    e.path: e.sha
                    for e in iter_tree_contents(store, tree, max_depth=64)
                    if stat.S_ISREG(e.mode)
                }

        def blob(oid):
            if oid is None:
                return None
            obj = store[oid]
            if obj.type_name != b"blob" or len(obj.data) > files.MAX_FILE or b"\0" in obj.data:
                raise files.Denied("Large or binary content omitted.")
            return obj.data.decode("utf-8")

        output, total = [], 0
        paths = [name.encode()] if name else sorted(set(indexed) | set(head))
        for raw in paths:
            try:
                path = raw.decode("utf-8")
                files.parts(path)
                if staged and head.get(raw) == indexed.get(raw):
                    continue
                old = blob((head if staged else indexed).get(raw))
                if staged:
                    new = blob(indexed.get(raw))
                else:
                    try:
                        new = files.read(root, path)
                    except FileNotFoundError:
                        new = None
                if old is None and new is None:
                    continue
                if old is not None:
                    old = old.replace("\r\n", "\n")
                if new is not None:
                    new = new.replace("\r\n", "\n")
                if old == new:
                    continue
                patch = files.diff(path, old, new) or f"Empty file change: {path}\n"
                output.append(patch)
                total += len(patch)
                if total > files.MAX_RESULT:
                    break
            except (UnicodeError, files.Denied, OSError):
                if name:
                    raise files.Denied("Path excluded, unreadable or binary.")
        return files.bounded("".join(output)) or "No matching text changes."
    finally:
        store.close()


async def mcp(payload, root):
    from mcp import ClientSession, StdioServerParameters
    from mcp.client.stdio import stdio_client

    server, tool, args = payload["target"]
    if server == "workspace":
        command = sys.executable
        argv = [str(Path(__file__).with_name("workspace_mcp.py")), str(root)]
    else:
        command, argv = payload["launch"]
    params = StdioServerParameters(command=command, args=argv, cwd=str(Path(__file__).parent))
    async with stdio_client(params) as (rx, tx), ClientSession(rx, tx) as session:
        await session.initialize()
        catalog = await session.list_tools()
        if not tool:
            return json.dumps(
                [
                    {"name": t.name, "description": t.description, "input": t.inputSchema}
                    for t in catalog.tools
                ],
                ensure_ascii=False,
                indent=2,
            )
        if tool not in {t.name for t in catalog.tools}:
            raise files.Denied("Tool not advertised by this server.")
        result = await session.call_tool(tool, args)
        data = "\n".join(block.text for block in result.content if block.type == "text")
        if not data and result.structuredContent:
            data = json.dumps(result.structuredContent, ensure_ascii=False)
        return ("MCP error\n" if result.isError else "") + (data or "[no text returned]")


def run(payload):
    kind = payload["name"]
    if kind in ("browse", "feed", "agenda", "event", "draft"):
        import assistant_tools

        return assistant_tools.run(payload)
    root = files.reviewed_root(payload)
    if kind in ("search", "symbols", "diagnostics", "slice"):
        import intelligence

        return intelligence.query(root, kind, payload["value"])
    if kind == "terminal":
        return terminal(root, payload["value"])
    if kind == "git_diff":
        return git_diff(root, payload["value"])
    if kind == "mcp":
        return asyncio.run(asyncio.wait_for(mcp(payload, root), timeout=20))
    raise files.Denied("Unsupported operation.")


if __name__ == "__main__":
    try:
        payload = json.loads(sys.stdin.buffer.readline())
        job = limit_worker(payload["name"])
        answer = {"result": files.bounded(run(payload))}
    except files.Denied as exc:
        answer = {"error": str(exc)}
    except Exception as exc:  # noqa: BLE001 - keep provider details off the wire
        answer = {
            "error": f"Operation failed ({type(exc).__name__}). Check the workspace or server configuration."
        }
    print(json.dumps(answer), flush=True)
