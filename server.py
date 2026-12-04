#!/usr/bin/env python3
"""Probably Stolen chem-site: 정적 파일 서버 (표준 라이브러리만 사용).
.wasm 을 application/wasm 으로 내보내야 브라우저가 WebAssembly 를 스트리밍 컴파일한다.
해시 이름 자산은 길게 캐시하고, index.html 만 짧게 둔다."""
import argparse
import functools
import http.server
import os


# 클라이언트 라우트. 파일은 없고, 새로고침 때 index.html 을 돌려준다.
APP_ROUTES = {
    "/chem",
    "/brewing",
    "/hydroponics",
    "/junker",
    "/aqua",
    "/rats",
    "/guns",
}


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript; charset=utf-8",
        ".css": "text/css; charset=utf-8",
        ".html": "text/html; charset=utf-8",
        ".webp": "image/webp",
        ".gz": "application/gzip",
    }

    def end_headers(self):
        path = self.path.split("?", 1)[0]
        name = os.path.basename(path)
        if name in ("", "/", "index.html") or path.endswith(".html"):
            # Redeploys must pick up a fresh entry document.
            self.send_header("Cache-Control", "no-cache")
        elif (
            name.startswith("probably-stolen-chem-")
            or name.startswith("style-")
            or name.endswith(".wasm")
            or name.endswith(".wasm.gz")
        ):
            # Trunk content-hashes these filenames.
            self.send_header("Cache-Control", "public, max-age=31536000, immutable")
        elif "/game/" in path or path.startswith("/game/"):
            self.send_header("Cache-Control", "public, max-age=604800")
        else:
            self.send_header("Cache-Control", "public, max-age=3600")
        self.send_header("X-Content-Type-Options", "nosniff")
        super().end_headers()

    def do_GET(self):
        path = self.path.split("?", 1)[0]
        route = path.rstrip("/") or "/"
        if route in APP_ROUTES:
            self.path = "/index.html"
        super().do_GET()

    def log_message(self, fmt, *args):  # journal 을 조용하게
        pass


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, required=True)
    ap.add_argument("--dir", required=True)
    ap.add_argument("--bind", default="0.0.0.0")
    a = ap.parse_args()
    handler = functools.partial(Handler, directory=a.dir)
    with http.server.ThreadingHTTPServer((a.bind, a.port), handler) as srv:
        srv.serve_forever()


if __name__ == "__main__":
    main()
