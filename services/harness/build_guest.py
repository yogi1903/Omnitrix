"""Trusted bootstrap run by isolated Alpine Python *inside* bubblewrap."""

import ctypes as c
import errno
import json
import os
import resource
import sys
from pathlib import Path

if os.getuid() == 0 or os.getcwd() != "/work" or Path("/mnt").exists():
    raise SystemExit("Missing sandbox boundary")

# Keep AF_VSOCK and other host communication channels unavailable even in a VM.
lib = c.CDLL("libseccomp.so.2")
lib.seccomp_init.restype = c.c_void_p
ctx = c.c_void_p(lib.seccomp_init(0x7FFF0000))  # SCMP_ACT_ALLOW
if not ctx:
    raise SystemExit("Cannot configure seccomp")


class Match(c.Structure):
    _fields_ = [("arg", c.c_uint), ("op", c.c_uint), ("a", c.c_uint64), ("b", c.c_uint64)]


def deny(name, condition=None):
    number = lib.seccomp_syscall_resolve_name(name.encode())
    if number < 0 or lib.seccomp_rule_add_array(
        ctx,
        0x50000 | errno.EPERM,
        number,
        int(condition is not None),
        c.byref(condition) if condition is not None else None,
    ):
        raise SystemExit("Cannot restrict " + name)


# SCMP_CMP_NE, AF_UNIX. Keep local pipes for test runners and compilers.
deny("socket", Match(0, 1, 1, 0))
deny("socketpair", Match(0, 1, 1, 0))
for syscall in (
    "io_uring_setup",
    "mount",
    "ptrace",
    "bpf",
    "keyctl",
    "add_key",
    "request_key",
    "setns",
    "unshare",
    "perf_event_open",
):
    deny(syscall)
if lib.seccomp_load(ctx):
    raise SystemExit("Cannot load seccomp policy")
lib.seccomp_release(ctx)

for kind, limit in (
    (resource.RLIMIT_CORE, 0),
    (resource.RLIMIT_NPROC, 160),
    (resource.RLIMIT_CPU, 100),
    (resource.RLIMIT_AS, 6 * 1024**3),
    (resource.RLIMIT_FSIZE, 256 * 1024**2),
    (resource.RLIMIT_NOFILE, 1024),
):
    resource.setrlimit(kind, (limit, limit))
data = json.load(sys.stdin)
Path("/tmp/home").mkdir(exist_ok=True)
for name, text in data["files"].items():
    path = Path(name)
    if not path.is_relative_to("/work") or ".." in path.parts:
        raise SystemExit("Invalid snapshot path")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(text.encode("utf-8"))
os.execv("/bin/bash", ["bash", "--noprofile", "--norc", "-o", "pipefail", "-c", data["command"]])
