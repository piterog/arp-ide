"""Minimal disposable LSP server for a server-initiated JSON-RPC request regression."""

import json
from pathlib import Path
import sys


def send(value):
    data = json.dumps(value).encode()
    sys.stdout.buffer.write(f"Content-Length: {len(data)}\r\n\r\n".encode() + data)
    sys.stdout.buffer.flush()


def receive():
    length = None
    while True:
        line = sys.stdin.buffer.readline()
        if not line:
            return None
        if line in (b"\r\n", b"\n"):
            break
        if line.lower().startswith(b"content-length:"):
            length = int(line.split(b":", 1)[1])
    return json.loads(sys.stdin.buffer.read(length))


pending = None
while (message := receive()) is not None:
    method = message.get("method")
    if method == "initialize":
        send({"jsonrpc": "2.0", "id": message["id"], "result": {"capabilities": {"positionEncoding": "utf-16", "definitionProvider": True}}})
    elif method == "textDocument/definition":
        pending = message
        Path(".arp-fake-lsp-requested").write_text("requested", encoding="utf-8")
        send({"jsonrpc": "2.0", "id": message["id"], "method": "window/showMessageRequest", "params": {"type": 3, "message": "fixture", "actions": []}})
    elif method == "shutdown":
        send({"jsonrpc": "2.0", "id": message["id"], "result": None})
    elif method == "exit":
        break
    elif method is None and pending is not None and message.get("id") == pending["id"]:
        Path(".arp-fake-lsp-response").write_text(json.dumps(message), encoding="utf-8")
        if "result" in message and message["result"] is None:
            uri = pending["params"]["textDocument"]["uri"]
            send({"jsonrpc": "2.0", "id": pending["id"], "result": [{"uri": uri, "range": {"start": {"line": 2, "character": 9}, "end": {"line": 2, "character": 17}}}]})
        pending = None
