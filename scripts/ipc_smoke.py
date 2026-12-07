"""Offline process-level IPC and MCP tests; no Zalo account or network."""
import json
import os
import queue
import socket
import struct
import subprocess
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target/debug"

def request(path, value):
    with socket.socket(socket.AF_UNIX) as conn:
        conn.settimeout(5)
        conn.connect(str(path))
        body = json.dumps(value).encode()
        conn.sendall(struct.pack(">I", len(body)) + body)
        def exact(n):
            result = bytearray()
            while len(result) < n:
                chunk = conn.recv(n - len(result))
                if not chunk:
                    raise EOFError("IPC closed")
                result.extend(chunk)
            return bytes(result)
        size = struct.unpack(">I", exact(4))[0]
        assert 0 < size <= 2 * 1024 * 1024
        return json.loads(exact(size))

def mcp_check(env, cached=False):
    with subprocess.Popen([str(TARGET / "zalo-mcp"), "--gateway"],
                          env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, encoding="utf-8") as proc:
        replies = queue.Queue()
        def read():
            for line in proc.stdout:
                replies.put(json.loads(line))
        threading.Thread(target=read, daemon=True).start()
        serial = 0
        def send(method, params, notify=False):
            nonlocal serial
            serial += 1
            payload = {"jsonrpc":"2.0","method":method,"params":params}
            if not notify:
                payload["id"] = serial
            proc.stdin.write(json.dumps(payload) + "\n")
            proc.stdin.flush()
            if notify:
                return None
            while True:
                reply = replies.get(timeout=10)
                if reply.get("id") == serial:
                    assert "error" not in reply, reply
                    return reply["result"]
        def tool(name, args):
            result = send("tools/call", {"name":name,"arguments":args})
            assert not result.get("isError"), result
            return json.loads(result["content"][0]["text"])
        try:
            send("initialize", {"protocolVersion":"2025-11-25","capabilities":{},
                                "clientInfo":{"name":"ipc-test","version":"1"}})
            send("notifications/initialized", {}, notify=True)
            assert {t["name"] for t in send("tools/list", {})["tools"]} == {
                "zalo_status","zalo_list_conversations","zalo_read_messages","zalo_search_messages"}
            assert tool("zalo_status", {})["mode"] == "synthetic_fixture"
            assert tool("zalo_status", {})["cache_enabled"] == cached
            assert tool("zalo_list_conversations", {})["conversations"] == [{"id":"8"}]
            assert tool("zalo_read_messages", {"conversation_id":"9","limit":1})["error"] == "access_denied"
            assert tool("zalo_read_messages", {"conversation_id":"8","limit":11})["error"] == "invalid_request"
            assert tool("zalo_read_messages", {"conversation_id":"8","limit":1,"offset":1})["messages"][0]["id"] == "fixture-2"
            search = {"conversation_id":"8","phrase":"Zalo connection","limit":5}
            result = tool("zalo_search_messages", search)
            if cached:
                assert result["source"] == "local_cache"
                assert result["mode"] == "synthetic_fixture"
                assert result["messages"][0]["id"] == "fixture-2"
            else:
                assert result["error"] == "storage_unavailable"
            search["conversation_id"] = "9"
            assert tool("zalo_search_messages", search)["error"] == "access_denied"
        finally:
            proc.kill()
            proc.wait(timeout=5)

def scenario(cached):
    with tempfile.TemporaryDirectory(prefix="zalo-ipc-") as tmp:
        path = Path(tmp) / "core.sock"
        env = dict(os.environ, ZALO_SOCKET=str(path), ZALO_CLIENT_UID=str(os.getuid()),
                   ZALO_DAEMON_UID=str(os.getuid()), ZALO_ACCOUNT_ID="7",
                   ZALO_ALLOWED_IDS="8,9")
        for key in ("ZALO_CACHE_DIR", "ZALO_CACHE_KEY_FILE"):
            env.pop(key, None)
        if cached:
            cache_dir = Path(tmp) / "cache"
            key_dir = Path(tmp) / "keys"
            cache_dir.mkdir(mode=0o700)
            key_dir.mkdir(mode=0o700)
            key_file = key_dir / "cache.key"
            key_file.write_bytes(os.urandom(32))
            key_file.chmod(0o600)
            env.update(ZALO_CACHE_DIR=str(cache_dir), ZALO_CACHE_KEY_FILE=str(key_file))
        with subprocess.Popen([str(TARGET / "zalo-daemon"), "--fixture"], env=env) as daemon:
            try:
                deadline = time.monotonic() + 5
                while not path.exists():
                    assert daemon.poll() is None
                    assert time.monotonic() < deadline
                    time.sleep(.05)
                assert request(path, {"op":"status"})["data"]["live_verified"] is False
                assert request(path, {"op":"read","account_id":"99","conversation_id":"8",
                                      "offset":0,"limit":1})["code"] == "access_denied"
                assert request(path, {"op":"read","account_id":"7","conversation_id":"10",
                                      "offset":0,"limit":1})["code"] == "access_denied"
                assert request(path, {"op":"send"})["code"] == "invalid_request"
                assert request(path, {"op":"status","extra":True})["code"] == "invalid_request"
                assert request(path, {"op":"list","account_id":"7","extra":True})["code"] == "invalid_request"
                assert request(path, {"op":"read","account_id":"7","conversation_id":"8",
                                      "offset":0,"limit":1,"extra":True})["code"] == "invalid_request"
                with socket.socket(socket.AF_UNIX) as conn:
                    conn.settimeout(5)
                    conn.connect(str(path))
                    conn.sendall(struct.pack(">I", 4097))
                    assert conn.recv(4), "oversize should produce a bounded error"
                gateway_env = dict(env, ZALO_ALLOWED_IDS="8")
                for key in ("ZALO_CACHE_DIR", "ZALO_CACHE_KEY_FILE"):
                    gateway_env.pop(key, None)
                mcp_check(gateway_env, cached)
                print(f"IPC + MCP fixture end-to-end (cache={cached}): PASS")
            finally:
                daemon.terminate()
                daemon.wait(timeout=5)

if __name__ == "__main__":
    scenario(False)
    scenario(True)
