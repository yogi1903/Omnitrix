"""Use native Tree-sitter grammars on policy-filtered text, with no project imports."""

import importlib
import subprocess
import sys
from functools import lru_cache
from pathlib import Path

import workspace_files as files

GRAMMARS = {
    ".py": "python",
    ".rs": "rust",
    ".js": "javascript",
    ".jsx": "javascript",
    ".mjs": "javascript",
    ".ts": "typescript",
    ".tsx": "tsx",
    ".json": "json",
}
DEFINITIONS = {
    "function_definition",
    "class_definition",
    "function_item",
    "struct_item",
    "enum_item",
    "impl_item",
    "trait_item",
    "mod_item",
    "type_item",
    "const_item",
    "function_declaration",
    "class_declaration",
    "method_definition",
    "interface_declaration",
    "type_alias_declaration",
    "variable_declarator",
    "enum_declaration",
    "generator_function_declaration",
}


@lru_cache
def parser(kind):
    from tree_sitter import Language, Parser

    module = importlib.import_module("tree_sitter_" + ("typescript" if kind == "tsx" else kind))
    name = "language_" + kind if kind in ("typescript", "tsx") else "language"
    return Parser(Language(getattr(module, name)()))


def inspect_source(path, text, diagnostics):
    kind = GRAMMARS.get(Path(path).suffix.lower())
    if not kind:
        return
    data = text.encode()
    tree = parser(kind).parse(data)
    pending = [tree.root_node]
    while pending:
        node = pending.pop()
        pos = f"{path}:{node.start_point.row + 1}:{node.start_point.column + 1}"
        if diagnostics:
            if node.is_error or node.is_missing:
                yield f"{pos}  " + (f"Missing {node.type}" if node.is_missing else "Syntax error")
            if not node.has_error:
                continue
        elif node.type in DEFINITIONS:
            name = node.child_by_field_name("name") or node.child_by_field_name("type")
            if name:
                yield f"{pos}  {node.type}  {name.text[:160].decode('utf-8', 'replace')}"
        pending.extend(reversed(node.children))
    if diagnostics and kind == "python":
        tool = Path(sys.executable).with_name("ruff.exe")
        result = subprocess.run(
            [
                tool,
                "check",
                "--isolated",
                "--no-cache",
                "--output-format=concise",
                "--stdin-filename",
                "source.py",
                "-",
            ],
            input=data,
            capture_output=True,
            timeout=4,
            check=False,
            creationflags=subprocess.CREATE_NO_WINDOW,
        )
        if result.returncode > 1:
            raise files.Denied("Ruff diagnostics unavailable.")
        for line in result.stdout.decode("utf-8", "replace").splitlines():
            if "source.py:" in line:
                yield path + ":" + line.split("source.py:", 1)[1]


def query(root, kind, value):
    diagnostic = kind == "diagnostics"
    partial = False
    if diagnostic or kind == "slice":
        path, _, bounds = value.partition("#") if not diagnostic else (value, "", "")
        text = files.read(root, path)
        if kind == "slice":
            first, _, last = bounds.partition("-")
            if (
                not first.isdecimal()
                or not last.isdecimal()
                or not 1 <= int(first) <= int(last) <= int(first) + 199
            ):
                raise files.Denied("Use file#start-end with up to 200 lines.")
            lines = text.splitlines()[int(first) - 1 : int(last)]
            return files.bounded("\n".join(f"{i}  {line}" for i, line in enumerate(lines, int(first))))
        if Path(path).suffix.lower() not in GRAMMARS:
            raise files.Denied("Choose Python, Rust, JavaScript, TypeScript, TSX or JSON.")
        corpus = {path: text}
    else:
        directory = "."
        if value.startswith("in:"):
            directory, sep, value = value[3:].partition(" ")
            if not sep or not value.strip():
                raise files.Denied("Use in:src query to search one subtree.")
        with files.selected(root, directory, directory=True) as folder:
            snapshot, partial = files.snapshot(folder)
            corpus = {
                (folder.relative_to(root) / key.removeprefix("/work/")).as_posix(): text
                for key, text in snapshot.items()
            }
    result = []
    needle = value.casefold()
    for path, text in sorted(corpus.items()):
        if kind == "search":
            rows = (
                f"{path}:{i}  {line[:260]}"
                for i, line in enumerate(text.splitlines(), 1)
                if needle in line.casefold()
            )
        else:
            rows = (
                line
                for line in inspect_source(path, text, diagnostic)
                if diagnostic or needle == "*" or needle in line.casefold()
            )
        for row in rows:
            result.append(row)
            if len(result) >= 120:
                return files.bounded("\n".join(result) + "\n[limit reached, narrow the query]")
    if not result:
        result.append("No syntax or lint issues found." if diagnostic else "No matches.")
    if partial:
        result.append("[partial snapshot]")
    return files.bounded("\n".join(result))
