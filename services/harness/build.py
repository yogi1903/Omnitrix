"""Run a disposable build. User input goes only to the isolated guest's stdin."""

import json
import os
import queue
import subprocess
import threading
import time
from pathlib import Path

import workspace_files as files


def launcher():
    wsl = Path(os.environ["SystemRoot"]) / "System32" / "wsl.exe"
    args = [
        str(wsl),
        "-d",
        "Omnitrix-Build",
        "-u",
        "omni",
        "--cd",
        "/",
        "--exec",
        "/bin/busybox",
        "timeout",
        "-k",
        "3",
        "120",
        "/usr/bin/bwrap",
        "--unshare-all",
        "--unshare-user",
        "--disable-userns",
        "--new-session",
        "--die-with-parent",
        "--cap-drop",
        "ALL",
        "--clearenv",
    ]
    for name in ("/bin", "/lib", "/usr", "/etc/passwd", "/etc/group", "/etc/ssl/certs"):
        args.extend(["--ro-bind", name, name])
    args.extend(
        [
            "--dev",
            "/dev",
            "--proc",
            "/proc",
            "--size",
            str(256 * 1024**2),
            "--tmpfs",
            "/tmp",
            "--size",
            str(2 * 1024**3),
            "--tmpfs",
            "/work",
            "--chdir",
            "/work",
        ]
    )
    env = {
        "PATH": "/usr/local/bin:/usr/bin:/bin",
        "HOME": "/tmp/home",
        "USER": "omni",
        "LANG": "C.UTF-8",
        "CI": "1",
        "CARGO_NET_OFFLINE": "true",
        "CARGO_BUILD_JOBS": "3",
        "npm_config_offline": "true",
        "POWERSHELL_TELEMETRY_OPTOUT": "1",
        "DOTNET_GCHeapHardLimit": "10000000",
        "DOTNET_EnableDiagnostics": "0",
        "DOTNET_PROCESSOR_COUNT": "2",
        "PYTHONUNBUFFERED": "1",
        "TERM": "dumb",
    }
    for key, value in env.items():
        args.extend(["--setenv", key, value])
    return args + [
        "/usr/bin/python3",
        "-I",
        "-c",
        Path(__file__).with_name("build_guest.py").read_text(encoding="utf-8"),
    ]


def execute(root, command, cancelled, progress):
    tree, partial = files.snapshot(root)
    data = json.dumps({"command": command, "files": tree}, ensure_ascii=False).encode()
    if cancelled.is_set():
        raise files.Denied("Build cancelled.")
    chunks = queue.SimpleQueue()
    try:
        proc = subprocess.Popen(
            launcher(),
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            creationflags=subprocess.CREATE_NO_WINDOW,
            env={
                k: os.environ[k]
                for k in ("SystemRoot", "WINDIR", "USERPROFILE", "LOCALAPPDATA", "TEMP", "TMP")
                if k in os.environ
            },
        )
    except OSError as exc:
        raise files.Denied("Install WSL2 and run scripts/setup-build.ps1.") from exc

    def feed():
        try:
            with proc.stdin:
                proc.stdin.write(data)
        except OSError:
            return

    def read():
        count = 0
        try:
            while block := proc.stdout.read1(4096):
                count += len(block)
                if count > 512 * 1024:
                    chunks.put(False)
                    break
                chunks.put(block)
        finally:
            chunks.put(None)

    deadline = time.monotonic() + 130
    output = bytearray()
    last = 0
    threading.Thread(target=feed, daemon=True).start()
    threading.Thread(target=read, daemon=True).start()
    try:
        while True:
            if cancelled.is_set() or time.monotonic() > deadline:
                raise files.Denied("Build stopped or timed out. Guest limit is 120 seconds.")
            try:
                block = chunks.get(timeout=0.2)
            except queue.Empty:
                continue
            if block is None:
                break
            if block is False:
                raise files.Denied("Build exceeded the 512 KiB output limit.")
            output.extend(block)
            if time.monotonic() - last >= 0.2:
                last = time.monotonic()
                progress(output[-500:].decode("utf-8", "replace").replace("\0", "").strip())
        code = proc.wait(timeout=3)
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait(timeout=5)
        proc.stdout.close()
    text = output.decode("utf-8", "replace").replace("\0", "").strip()
    if len(text) > 21000:
        text = text[:4000] + "\n[output clipped]\n" + text[-16000:]
    note = " · partial snapshot" if partial else ""
    if code and ("WSL" in text or "bwrap:" in text or "Wsl/" in text):
        text += "\nCheck WSL2 and run scripts/setup-build.ps1."
    return f"Alpine /work · exit {code}{note}\n{text}"
