"""Bundled read-only MCP server. Root is provided only by the trusted launcher."""

import sys

import workspace_files as files
from mcp.server.fastmcp import FastMCP
from project_ops import git_diff

server = FastMCP("Omnitrix workspace")
root = files.root_dir(sys.argv[1])


@server.tool()
def list_files(path: str = ".") -> str:
    """List a relative directory in the selected workspace."""
    return files.listing(root, path)


@server.tool()
def read_file(path: str) -> str:
    """Read a small UTF-8 file from the selected workspace."""
    return files.bounded(files.read(root, path))


@server.tool()
def changes(staged: bool = False) -> str:
    """Preview unstaged or staged Git text changes."""
    return git_diff(root, "--cached" if staged else "")


if __name__ == "__main__":
    server.run(transport="stdio")
