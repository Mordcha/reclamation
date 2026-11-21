#!/usr/bin/env python3
"""Local WebDAV test server.

Speaks just enough of WebDAV for the spike: OPTIONS, GET, HEAD, PUT, MKCOL,
PROPFIND. DELETE and MOVE are refused. A PUT over an existing file is allowed
only when the bytes are identical, so a device can retry an upload and cannot
rewrite someone else's file.

Binds to 127.0.0.1 unless --host is set. This process is a test double for
the NAS folder. It is not part of the app.
"""

from __future__ import annotations

import argparse
import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlparse
import xml.sax.saxutils as saxutils


class State:
    def __init__(self, root: Path, journal: Path | None) -> None:
        self.root = root
        self.journal = journal
        self.lock = threading.Lock()
        root.mkdir(parents=True, exist_ok=True)

    def record(self, method: str, path: str, status: int) -> None:
        if self.journal is None:
            return
        line = json.dumps({"method": method, "path": path, "status": status})
        with self.lock:
            with self.journal.open("a", encoding="utf-8") as handle:
                handle.write(line + "\n")


def safe_path(root: Path, url_path: str) -> Path | None:
    parsed = unquote(urlparse(url_path).path)
    if parsed.startswith("//") or "\\" in parsed:
        return None
    parts = [part for part in parsed.split("/") if part not in ("", ".")]
    if any(part == ".." for part in parts):
        return None
    return root.joinpath(*parts)


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    server_version = "ReclamationSpikeDAV/0.1"

    def log_message(self, fmt: str, *args) -> None:
        return

    @property
    def state(self) -> State:
        return self.server.state  # type: ignore[attr-defined]

    def _drain(self) -> None:
        length = self.headers.get("Content-Length")
        if not length:
            return
        try:
            count = int(length)
        except ValueError:
            return
        if 0 < count <= 64 * 1024 * 1024:
            self.rfile.read(count)

    def _send(self, status: int, body: bytes = b"", content_type: str | None = None, extra=None) -> None:
        self.send_response(status)
        self.send_header("DAV", "1")
        self.send_header("Content-Length", str(len(body)))
        if content_type:
            self.send_header("Content-Type", content_type)
        if extra:
            for key, value in extra:
                self.send_header(key, value)
        self.end_headers()
        if body and self.command != "HEAD":
            self.wfile.write(body)
        self.state.record(self.command, urlparse(self.path).path, status)

    def do_OPTIONS(self) -> None:
        self._drain()
        self._send(
            200,
            extra=[("Allow", "OPTIONS, GET, HEAD, PUT, PROPFIND, MKCOL")],
        )

    def do_GET(self) -> None:
        self._drain()
        self._read()

    def do_HEAD(self) -> None:
        self._drain()
        self._read()

    def _read(self) -> None:
        path = safe_path(self.state.root, self.path)
        if path is None:
            self._send(400)
            return
        if not path.is_file():
            self._send(404)
            return
        # HEAD reports Content-Length and skips the body in _send.
        self._send(200, path.read_bytes(), "application/octet-stream")

    def do_PUT(self) -> None:
        path = safe_path(self.state.root, self.path)
        if path is None:
            self._send(400)
            return
        if path.is_dir():
            self._send(409)
            return
        length = self.headers.get("Content-Length")
        if length is None:
            self._send(411)
            return
        try:
            count = int(length)
        except ValueError:
            self._send(400)
            return
        if count < 0 or count > 64 * 1024 * 1024:
            self._send(413)
            return
        body = self.rfile.read(count)
        if len(body) != count:
            self._send(400)
            return
        if not path.parent.is_dir():
            self._send(409)
            return
        if path.exists():
            if path.read_bytes() == body:
                self._send(204)
            else:
                self._send(409)
            return
        tmp = path.with_suffix(path.suffix + ".tmp")
        tmp.write_bytes(body)
        tmp.replace(path)
        self._send(201)

    def do_MKCOL(self) -> None:
        self._drain()
        path = safe_path(self.state.root, self.path)
        if path is None:
            self._send(400)
            return
        if path.exists():
            self._send(405 if not path.is_dir() else 204)
            return
        if not path.parent.is_dir():
            self._send(409)
            return
        path.mkdir()
        self._send(201)

    def do_PROPFIND(self) -> None:
        self._drain()
        path = safe_path(self.state.root, self.path)
        if path is None:
            self._send(400)
            return
        if not path.exists():
            self._send(404)
            return
        depth = self.headers.get("Depth", "1")
        if depth not in ("0", "1"):
            self._send(403)
            return
        entries = [path]
        if depth == "1" and path.is_dir():
            entries.extend(sorted(path.iterdir(), key=lambda item: item.name))
        parts = []
        for entry in entries:
            href = "/" + entry.relative_to(self.state.root).as_posix()
            if entry.is_dir() and not href.endswith("/"):
                href += "/"
            kind = "<D:collection/>" if entry.is_dir() else ""
            size = 0 if entry.is_dir() else entry.stat().st_size
            href_xml = saxutils.escape(href)
            parts.append(
                "<D:response>"
                f"<D:href>{href_xml}</D:href>"
                "<D:propstat><D:prop>"
                f"<D:resourcetype>{kind}</D:resourcetype>"
                f"<D:getcontentlength>{size}</D:getcontentlength>"
                "</D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat>"
                "</D:response>"
            )
        body = (
            '<?xml version="1.0" encoding="utf-8"?>'
            '<D:multistatus xmlns:D="DAV:">' + "".join(parts) + "</D:multistatus>"
        ).encode("utf-8")
        self._send(207, body, "application/xml; charset=utf-8")

    def do_DELETE(self) -> None:
        self._drain()
        self._send(405, extra=[("Allow", "OPTIONS, GET, HEAD, PUT, PROPFIND, MKCOL")])

    def do_MOVE(self) -> None:
        self._drain()
        self._send(405, extra=[("Allow", "OPTIONS, GET, HEAD, PUT, PROPFIND, MKCOL")])


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, required=True)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--journal", type=Path)
    args = parser.parse_args()
    if args.host not in ("127.0.0.1", "localhost"):
        raise SystemExit("refusing to bind a non-local host")
    state = State(args.root, args.journal)
    server = ThreadingHTTPServer((args.host, args.port), Handler)
    server.state = state  # type: ignore[attr-defined]
    server.serve_forever()


if __name__ == "__main__":
    main()
