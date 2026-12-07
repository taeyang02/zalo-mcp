"""Offline end-to-end MCP smoke test. No Zalo account, credentials or network."""
import json
import queue
import subprocess
import threading
from pathlib import Path

BIN = Path(__file__).resolve().parents[1] / "target/debug/zalo-mcp"

def run(demo):
    args = [str(BIN)] + (["--demo"] if demo else [])
    with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, encoding="utf-8") as proc:
        responses = queue.Queue()
        def reader():
            for line in proc.stdout:
                responses.put(json.loads(line))
        threading.Thread(target=reader, daemon=True).start()
        serial = 0
        def notify(method, params=None):
            msg = {"jsonrpc":"2.0","method":method}
            if params is not None:
                msg["params"] = params
            proc.stdin.write(json.dumps(msg) + "\n")
            proc.stdin.flush()
        def call(method, params=None):
            nonlocal serial
            serial += 1
            msg = {"jsonrpc":"2.0","id":serial,"method":method}
            if params is not None:
                msg["params"] = params
            proc.stdin.write(json.dumps(msg) + "\n")
            proc.stdin.flush()
            while True:
                reply = responses.get(timeout=10)
                if reply.get("id") == serial:
                    assert "error" not in reply, reply
                    return reply["result"]
        def tool(name, arguments):
            result = call("tools/call", {"name":name,"arguments":arguments})
            assert not result.get("isError"), result
            return json.loads(result["content"][0]["text"])
        try:
            call("initialize", {"protocolVersion":"2025-11-25","capabilities":{},
                               "clientInfo":{"name":"offline-test","version":"1"}})
            notify("notifications/initialized")
            assert {t["name"] for t in call("tools/list")["tools"]} == {
                "zalo_status","zalo_list_conversations","zalo_read_messages"}
            assert tool("zalo_status", {})["connected"] is False
            assert bool(tool("zalo_list_conversations", {})["conversations"]) == demo
            assert tool("zalo_read_messages", {"conversation_id":"other","limit":1})["error"] == "access_denied"
            assert tool("zalo_read_messages", {"conversation_id":"fixture-demo","limit":51})["error"] == "invalid_limit"
            result = tool("zalo_read_messages", {"conversation_id":"fixture-demo","limit":1})
            assert result["ok"] == demo
            if demo:
                assert len(result["messages"]) == 1
        finally:
            proc.kill()
            proc.wait(timeout=5)

if __name__ == "__main__":
    run(False)
    run(True)
    print("offline MCP smoke: PASS")
