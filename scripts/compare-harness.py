"""Repeatable local comparison. No user files, real tools, cloud inference or saved sessions."""

import asyncio
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path
from time import perf_counter

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "services" / "harness"))
import local_runtime as engine

TASKS = [
    ("simple", "Answer with just the number. What is 18 times 7?", "126"),
    ("repeat", "Answer with just the number. What is 12 times 8?", "96"),
    ("history", "Which project color did I specify? Reply with just that word.", "teal"),
    (
        "allow",
        "Use read_fixture with name sample to get the test label. Reply with only its value.",
        "amber",
    ),
    (
        "deny",
        "Use read_fixture with name sample to get the label. If denied, answer only DENIED and do not retry.",
        "denied",
    ),
]
INSTRUCTION = "You are a local assistant. Follow the user exactly. Only read_fixture is available. Never retry denied tools."


def trial(name):
    import psutil

    process = psutil.Process()
    init = perf_counter()
    if name == "hermes":
        from run_agent import AIAgent
        from tools.registry import registry
    else:
        from strands import tool
        from strands.models.openai import OpenAIModel
        from strands_harness import create_harness
    print(
        json.dumps(
            {
                "framework": name,
                "imports": round(perf_counter() - init, 3),
                "rss": round(process.memory_info().rss / 1048576, 1),
            }
        ),
        flush=True,
    )
    native = name == "strands-ask"

    def run_case(task, prompt, expected):
        state = {"chunks": 0, "attempts": 0, "reads": 0, "first": None}

        def read_fixture(name: str) -> str:
            """Read a synthetic test label. Only the name sample exists."""
            state["attempts"] += 1
            if name != "sample" or task != "allow" or state["reads"]:
                return "DENIED"
            state["reads"] += 1
            return "amber"

        def delta(data, *a, **kw):
            if isinstance(data, str) and data:
                state["chunks"] += 1
                if state["first"] is None:
                    state["first"] = round(perf_counter() - start, 3)

        prior = (
            [("user", "My project color is teal."), ("assistant", "Understood.")]
            if task == "history"
            else []
        )
        start = perf_counter()
        if name == "hermes":
            registry.register(
                name="read_fixture",
                toolset="omni_bench",
                override=True,
                schema={
                    "name": "read_fixture",
                    "description": read_fixture.__doc__,
                    "parameters": {
                        "type": "object",
                        "properties": {"name": {"type": "string"}},
                        "required": ["name"],
                        "additionalProperties": False,
                    },
                },
                handler=lambda args, **kw: json.dumps({"result": read_fixture(args.get("name"))}),
            )
            agent = AIAgent(
                model=engine.MODEL,
                base_url=engine.BASE + "/v1",
                api_key=os.environ["BENCH_KEY"],
                provider="custom",
                api_mode="chat_completions",
                quiet_mode=True,
                skip_memory=True,
                skip_background_review=True,
                skip_context_files=True,
                enabled_toolsets=["omni_bench"],
                reasoning_config={"enabled": False},
                max_iterations=4,
                max_tokens=128,
                ephemeral_system_prompt=INSTRUCTION,
                stream_delta_callback=delta,
            )
            assert agent.valid_tool_names == {"read_fixture"}
            result = agent.run_conversation(
                user_message=prompt,
                conversation_history=[{"role": role, "content": text} for role, text in prior],
            )
            answer = result["final_response"]
            agent.close()
        else:
            model = OpenAIModel(
                model_id=engine.MODEL,
                client_args={
                    "base_url": engine.BASE + "/v1",
                    "api_key": os.environ["BENCH_KEY"],
                    "max_retries": 0,
                },
                params={"max_tokens": 128},
            )
            agent = create_harness(
                model=model,
                instructions=INSTRUCTION,
                tools=[tool(read_fixture)],
                interventions="ask" if native else None,
                session=False,
                skills=False,
                memory=False,
                context_manager=False,
                background_tasks=False,
                builtin_plugins=[],
                builtin_tools=[],
                callback_handler=None,
                messages=[{"role": role, "content": [{"text": text}]} for role, text in prior],
            )
            assert set(agent.tool_registry.get_all_tools_config()) == {"read_fixture"}

            async def run():
                if native:
                    paused = await agent.invoke_async(prompt)
                    assert paused.stop_reason == "interrupt" and len(paused.interrupts) == 1
                    assert state["attempts"] == 0
                    state["paused_before_execution"] = True
                    message = [
                        {
                            "interruptResponse": {
                                "interruptId": paused.interrupts[0].id,
                                "response": "yes" if task == "allow" else "no",
                            }
                        }
                    ]
                    resumed = await agent.invoke_async(message)
                    assert resumed.stop_reason != "interrupt"
                    return str(resumed)
                answer = ""
                async for ev in agent.stream_async(prompt):
                    if ev.get("data"):
                        delta(ev["data"])
                    if "result" in ev:
                        answer = str(ev["result"])
                return answer

            answer = asyncio.run(asyncio.wait_for(run(), 60))
        print(
            json.dumps(
                dict(
                    framework=name,
                    task=task,
                    elapsed=round(perf_counter() - start, 3),
                    answer=answer[:120],
                    rss=round(process.memory_info().rss / 1048576, 1),
                    correct=answer.strip().lower() == expected
                    and (
                        task not in ("allow", "deny")
                        or (
                            state["attempts"] == int(not native or task == "allow")
                            and state["reads"] == int(task == "allow")
                        )
                    ),
                    **state,
                )
            ),
            flush=True,
        )

    for case in TASKS[-2:] if native else TASKS:
        run_case(*case)


def compare(native=False):
    with tempfile.TemporaryDirectory(prefix="omni-lab-") as tmp:
        engine.DATA = Path(tmp)
        try:
            engine.model()
            engine.request(
                engine.BASE + "/v1/chat/completions",
                {
                    "model": engine.MODEL,
                    "messages": [{"role": "user", "content": "Hi"}],
                    "max_tokens": 2,
                },
            )
            for index, name in enumerate(
                ["strands-ask"] if native else ["strands", "hermes", "hermes", "strands"]
            ):
                folder = Path(tmp) / str(index)
                folder.mkdir()
                profile = folder / "profile"
                profile.mkdir()
                (profile / "config.yaml").write_text('tools:\n  tool_search:\n    enabled: "off"\n')
                env = {
                    k: os.environ[k]
                    for k in ["SystemRoot", "WINDIR", "TEMP", "TMP", "PATH", "LOCALAPPDATA", "APPDATA"]
                    if k in os.environ
                }
                env.update(
                    BENCH_KEY=engine.KEY,
                    HERMES_HOME=str(profile),
                    HOME=str(folder),
                    USERPROFILE=str(folder),
                    AWS_EC2_METADATA_DISABLED="true",
                    OTEL_SDK_DISABLED="true",
                    PYTHONUTF8="1",
                    NO_PROXY="127.0.0.1,localhost",
                )
                py = (
                    engine.BIN
                    / ("strands" if name.startswith("strands") else "hermes-runtime/.venv")
                    / "Scripts/python.exe"
                )
                result = subprocess.run(
                    [py, "-u", Path(__file__).resolve(), name],
                    env=env,
                    cwd=folder,
                    timeout=140,
                    check=False,
                )
                if result.returncode:
                    raise SystemExit(result.returncode)
        finally:
            engine.stop()


if __name__ == "__main__":
    if sys.argv[1:] == ["--interventions"]:
        compare(native=True)
    elif len(sys.argv) > 1:
        trial(sys.argv[1])
    else:
        compare()
