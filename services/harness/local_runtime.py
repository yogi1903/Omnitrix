"""Start private local dependencies only when a user requests them."""
import os
from pathlib import Path
import secrets
import subprocess
import time
import urllib.request
import json

ROOT = Path(__file__).resolve().parents[2]
BIN = ROOT / "target"
DATA = Path(os.environ.get("OMNI_DATA", Path(os.environ["LOCALAPPDATA"]) / "Omnitrix"))
MODEL = "qwen4-35b-a3b"
BASE = "http://127.0.0.1:18471"
MEMORY = "http://127.0.0.1:18472"
KEY = secrets.token_urlsafe(32)
children = {}
http = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def request(url, payload=None, timeout=120, method=None):
    body = json.dumps(payload).encode() if payload is not None else None
    req = urllib.request.Request(url, data=body, method=method, headers={
        "Content-Type": "application/json", "Authorization": "Bearer " + KEY})
    with http.open(req, timeout=timeout) as response:
        return json.loads(response.read(4_000_000))


def start(name, command, env, health):
    if name in children and children[name].poll() is None:
        try:
            request(health, timeout=3)
            return
        except (OSError, ValueError) as exc:
            raise RuntimeError(f"{name} is still starting or unavailable") from exc
    DATA.mkdir(parents=True, exist_ok=True)
    with (DATA / (name + ".log")).open("wb") as log:
        children[name] = subprocess.Popen(command, cwd=DATA, stdin=subprocess.DEVNULL,
            stdout=log, stderr=log, env={**os.environ, **env}, creationflags=subprocess.CREATE_NO_WINDOW)
    for _ in range(600):
        if children[name].poll() is not None:
            raise RuntimeError(f"{name} stopped. Check {name}.log in the app data folder.")
        try:
            request(health, timeout=1)
            return
        except (OSError, ValueError):
            time.sleep(.4)
    raise RuntimeError(f"{name} is taking too long to start. Check {name}.log.")


def model():
    path = BIN / "local"
    start("llama", [path / "cuda" / "llama-server.exe", "-m",
        path / "Qwen4-35B-A3B-UD-IQ2_XS-00001-of-00002.gguf",
        "--alias", MODEL, "--host", "127.0.0.1", "--port", "18471", "-c", "65536",
        "-fa", "on", "-np", "1", "-ngl", "auto", "--fit-target", "2304",
        "-ot", "per_layer_token_embd.weight=CPU", "--n-cpu-moe", "6",
        "--jinja", "--chat-template-kwargs", '{"enable_thinking":false}', "--no-webui"],
        {"LLAMA_API_KEY": KEY}, BASE + "/v1/models")


def memory():
    model()
    config = {
        "DATABASE_URL": "pg0://omnitrix",
        "LLM_PROVIDER": "openai", "LLM_BASE_URL": BASE + "/v1",
        "LLM_API_KEY": KEY, "LLM_MODEL": MODEL, "MCP_ENABLED": "false",
        "TENANT_EXTENSION": "hindsight_api.extensions.builtin.tenant:ApiKeyTenantExtension",
        "TENANT_API_KEY": KEY, "EMBEDDINGS_PROVIDER": "onnx",
        "RERANKER_PROVIDER": "flashrank", "RERANKER_FLASHRANK_MODEL": "ms-marco-TinyBERT-L-2-v2",
    }
    start("hindsight", [BIN / "hindsight" / "Scripts" / "python.exe", "-m",
        "hindsight_api.main", "--host", "127.0.0.1", "--port", "18472"],
        {"HINDSIGHT_API_" + k: v for k, v in config.items()}, MEMORY + "/health")


def stop():
    for name, proc in reversed(list(children.items())):
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=10)
        if name == "hindsight":
            # TerminateProcess does not invoke Hindsight's atexit callback on Windows.
            subprocess.run([BIN / "hindsight" / "Scripts" / "python.exe", "-c",
                "import pg0; pg0.stop('omnitrix')"], cwd=DATA, timeout=30,
                stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                creationflags=subprocess.CREATE_NO_WINDOW)
    children.clear()
