"""Actual Rust personal snapshot MCP STDIO smoke, synthetic data only."""
import json
from pathlib import Path
import queue
import subprocess
import sys
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[1]
with tempfile.TemporaryDirectory(prefix="zps-", dir="/tmp") as tmp:
    snapshot = Path(tmp) / "snapshot.json"
    raw = json.loads((ROOT / "examples/personal-snapshot.synthetic.json").read_text())
    raw["conversations"] = raw["conversations"][:1]
    snapshot.write_text(json.dumps(raw), encoding="utf-8")
    snapshot.chmod(0o600)
    command = [sys.executable, str(ROOT / "scripts/local_fixture.py"),
               "--snapshot", str(snapshot), "--account", "7", "--allow", "8"]
    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, encoding="utf-8") as proc:
        responses = queue.Queue()
        def reader():
            for line in proc.stdout:
                responses.put(json.loads(line))
        threading.Thread(target=reader, daemon=True).start()
        counter = 0
        def send(method, params, notify=False):
            global counter
            counter += 1
            data = {"jsonrpc": "2.0", "method": method, "params": params}
            if not notify:
                data["id"] = counter
            proc.stdin.write(json.dumps(data) + "\n")
            proc.stdin.flush()
            if notify:
                return None
            while True:
                result = responses.get(timeout=15)
                if result.get("id") == counter:
                    assert "error" not in result
                    return result["result"]
        def tool(name, arguments):
            result = send("tools/call", {"name": name, "arguments": arguments})
            return json.loads(result["content"][0]["text"])
        try:
            send("initialize", {"protocolVersion":"2025-11-25", "capabilities":{},
                                "clientInfo":{"name":"personal-smoke","version":"1"}})
            send("notifications/initialized", {}, True)
            assert {t["name"] for t in send("tools/list", {})["tools"]} == {
                "zalo_status", "zalo_list_conversations", "zalo_read_messages", "zalo_search_messages"}
            status = tool("zalo_status", {})
            assert status["mode"] == "personal_snapshot" and not status["connected"]
            assert not status["writes_enabled"] and not status["cache_enabled"]
            listing = tool("zalo_list_conversations", {})
            assert listing["source"] == "personal_snapshot" and not listing["live"]
            assert listing["conversations"][0]["kind"] == "group"
            assert tool("zalo_read_messages", {"conversation_id":"8","limit":1})["messages"][0]["id"] == "m1"
            assert tool("zalo_search_messages", {"conversation_id":"8","phrase":"HỌP","limit":1})["messages"][0]["id"] == "m1"
            assert tool("zalo_read_messages", {"conversation_id":"9","limit":1})["error"] == "access_denied"
            assert tool("zalo_search_messages", {"conversation_id":"9","phrase":"x","limit":1})["error"] == "access_denied"
        finally:
            proc.stdin.close()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.terminate()
                proc.wait(timeout=5)
    assert proc.returncode == 0
print("Personal snapshot MCP smoke: PASS")
