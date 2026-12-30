"""Local text workspace boundary. No process or network access here."""

import contextlib
import difflib
import hashlib
import os
import stat
import tempfile
from pathlib import Path, PureWindowsPath

MAX_FILE = 128 * 1024
MAX_RESULT = 24000
SKIP = {
    "node_modules",
    "target",
    "__pycache__",
    "vendor",
    "dist",
    "build",
    "id_rsa",
    "id_ed25519",
    "credentials",
    "credentials.json",
    "secrets.json",
    "mcp_servers.json",
    "desktop.ini",
    "ntuser.dat",
    "thumbs.db",
}
SECRET_SUFFIX = (".pem", ".key", ".pfx", ".p12", ".kdbx", ".env", ".lnk", ".url", ".exe", ".dll")


class Denied(ValueError):
    """User-facing tool refusal."""


def bounded(text):
    return text if len(text) <= MAX_RESULT else text[:MAX_RESULT] + "\n[output truncated]"


def regular(path, *, directory=False):
    attrs = path.lstat()
    if stat.S_ISLNK(attrs.st_mode) or getattr(attrs, "st_file_attributes", 0) & 0x400:
        raise Denied("Links and reparse points are outside the workspace policy.")
    if directory:
        if not stat.S_ISDIR(attrs.st_mode):
            raise Denied("Expected a directory.")
    elif not stat.S_ISREG(attrs.st_mode) or attrs.st_nlink != 1:
        raise Denied("Only regular files without hard links are supported.")
    return attrs


def root_dir(value):
    if not value or str(value).startswith(("\\\\", "//")):
        raise Denied("Choose a local project folder with Ctrl+O first.")
    root = Path(value)
    if not root.is_absolute() or root == root.parent or ".." in root.parts:
        raise Denied("Select a project folder, not a drive or network root.")
    for parent in reversed([root, *root.parents]):
        regular(parent, directory=True)
    return root


def parts(name):
    # Apply Windows rules even to metadata supplied by Git and MCP.
    path = PureWindowsPath(name)
    if path.anchor or any(ord(c) < 32 or c in ':*?"<>|~' for c in name):
        raise Denied("Use a relative workspace path.")
    for part in path.parts:
        low = part.casefold()
        if (
            part.startswith(".")
            or part.endswith((" ", "."))
            or low in SKIP
            or low.endswith(SECRET_SUFFIX)
            or low.startswith("secrets.")
            or (
                os.path.isreserved(part)
                if hasattr(os.path, "isreserved")
                else PureWindowsPath(part).is_reserved()
            )
        ):
            raise Denied("Hidden, reserved, secret and generated paths are excluded.")
    return path.parts


@contextlib.contextmanager
def pin(directory):
    """Keep the selected directories from being renamed under a Windows file operation."""
    regular(directory, directory=True)
    if os.name != "nt":
        yield
        return
    import ctypes as c
    from ctypes import wintypes as w

    kernel = c.WinDLL("kernel32", use_last_error=True)
    create = kernel.CreateFileW
    create.restype = w.HANDLE
    create.argtypes = [w.LPCWSTR, w.DWORD, w.DWORD, c.c_void_p, w.DWORD, w.DWORD, w.HANDLE]
    handle = create(str(directory), 0, 3, None, 3, 0x02200000, None)
    if handle == w.HANDLE(-1).value:
        raise Denied("Could not pin the directory. Close any pending rename and retry.")
    try:
        regular(directory, directory=True)
        yield
    finally:
        kernel.CloseHandle(w.HANDLE(handle))


@contextlib.contextmanager
def selected(root, name, directory=False):
    components = parts(name)
    if not directory and not components:
        raise Denied("A file name is required.")
    with contextlib.ExitStack() as stack:
        path = root
        for parent in reversed([root, *root.parents]):
            if parent.parent != parent:
                stack.enter_context(pin(parent))
        for part in components if directory else components[:-1]:
            path /= part
            stack.enter_context(pin(path))
        yield path if directory else path / components[-1]


def content(path):
    attrs = regular(path)
    if attrs.st_size > MAX_FILE:
        raise Denied("File exceeds the 128 KiB workspace limit.")
    with path.open("rb") as stream:
        if not os.path.samestat(attrs, os.fstat(stream.fileno())):
            raise Denied("File changed while opening.")
        data = stream.read(MAX_FILE + 1)
    if b"\0" in data or len(data) > MAX_FILE:
        raise Denied("Only small UTF-8 text files are supported.")
    try:
        return data.decode("utf-8")
    except UnicodeError as error:
        raise Denied("A UTF-8 text file is required.") from error


def read(root, name):
    with selected(root, name) as path:
        return content(path)


def entries(root, name="."):
    with selected(root, name, directory=True) as directory:
        for item in directory.iterdir():
            try:
                parts(item.name)
                folder = item.is_dir()
                regular(item, directory=folder)
                yield item.name + ("/" if folder else "")
            except (OSError, Denied):
                continue


def listing(root, name="."):
    from itertools import islice

    names = list(islice(entries(root, name), 501))
    return "\n".join(sorted(names[:500])) + ("\n[more entries]" if len(names) > 500 else "")


def snapshot(root):
    # Do not give the shell a host mount, even for reads.
    files, pending, size, visited = {}, ["."], 0, 0
    partial = False
    while pending:
        directory = pending.pop()
        for item in entries(root, directory):
            visited += 1
            if visited > 3000 or len(files) >= 1000 or size >= 8 * 1024 * 1024:
                return files, True
            name = (Path(directory) / item).as_posix()
            if item.endswith("/"):
                if len(Path(name).parts) < 12:
                    pending.append(name)
                else:
                    partial = True
                continue
            try:
                text = read(root, name)
            except (Denied, OSError):
                partial = True
                continue
            size += len(text.encode("utf-8"))
            if size > 8 * 1024 * 1024:
                return files, True
            files["/work/" + name] = text
    return files, partial


def diff(name, old, new):
    left = "a/" + name if old is not None else "/dev/null"
    right = "b/" + name if new is not None else "/dev/null"
    lines = difflib.unified_diff(
        (old or "").splitlines(True), (new or "").splitlines(True), left, right
    )
    return "".join(
        line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in lines
    )


def prepare(root, name, text):
    if len(text.encode("utf-8")) > 24000 or "\0" in text:
        raise Denied("Write a UTF-8 file of at most 24 KB.")
    with selected(root, name) as path:
        try:
            old = content(path)
        except FileNotFoundError:
            old = None
        if old is not None and "\r\n" in old:
            text = text.replace("\r\n", "\n").replace("\n", "\r\n")
        if text == old:
            raise Denied("File is already up to date.")
        patch = diff(name, old, text)
        if len(patch) > 48000:
            raise Denied("Edit is too large for a complete preview.")
        expected = hashlib.sha256(old.encode()).digest() if old is not None else None
        return expected, text, patch or f"Create empty file {name}"


def apply(root, name, expected, text):
    with selected(root, name) as path:
        with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as stream:
            temp = Path(stream.name)
            stream.write(text.encode("utf-8"))
        try:
            if expected is None:
                # Windows rename refuses to overwrite a file created during review.
                if os.name == "nt":
                    os.rename(temp, path)
                else:
                    os.link(temp, path)
            else:
                if hashlib.sha256(content(path).encode()).digest() != expected:
                    raise Denied("File changed since the preview. Review a fresh diff.")
                os.replace(temp, path)
        finally:
            temp.unlink(missing_ok=True)
    return f"Saved {name} in the selected workspace."


def identity(root):
    attrs = regular(root, directory=True)
    return [attrs.st_dev, attrs.st_ino]


def reviewed_root(spec):
    root = root_dir(spec["root"])
    if identity(root) != spec["identity"]:
        raise Denied("Project folder changed during review. Choose it again.")
    return root
