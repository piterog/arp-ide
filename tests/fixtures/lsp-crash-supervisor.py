"""Disposable LSP process and descendant for desktop crash cleanup validation."""
import json
import os
from pathlib import Path
import subprocess
import sys

child = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(120)"])
Path(".arp-crash-pids").write_text(json.dumps({"analyzer": os.getpid(), "child": child.pid}), encoding="utf-8")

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

while (message := receive()) is not None:
    if message.get("method") == "initialize":
        data = json.dumps({"jsonrpc": "2.0", "id": message["id"], "result": {"capabilities": {"positionEncoding": "utf-16"}}}).encode()
        sys.stdout.buffer.write(f"Content-Length: {len(data)}\r\n\r\n".encode() + data)
        sys.stdout.buffer.flush()
    elif message.get("method") == "exit":
        break

# Do not exit on stdin EOF; the supervisor must terminate both processes after parent death.
child.wait()
