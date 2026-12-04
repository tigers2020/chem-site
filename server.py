#!/usr/bin/env python3
"""Probably Stolen chem-site: 정적 파일 서버 (표준 라이브러리만 사용).
.wasm 을 application/wasm 으로 내보내야 브라우저가 WebAssembly 를 스트리밍 컴파일한다.
해시 이름 자산은 길게 캐시하고, index.html 만 짧게 둔다."""
import argparse
import functools
import http.server
import os
import re


# 클라이언트 라우트. 파일은 없고, 새로고침 때 index.html 을 돌려준다.
# 값은 (제목, 설명). 크롤러가 자바스크립트 없이 읽도록 응답에 넣는다.
PAGE_META = {
    "/": (
        "Probably Stolen · Pawn shop calculators",
        "Fan calculators for the Probably Stolen pawn shop: chemistry, brewing and hydroponics amounts, plus junker, aquafarmer, rat and gunsmith step guides.",
    ),
    "/chem": (
        "Probably Stolen · Chemistry calculator + process",
        "Chemistry calculator for Probably Stolen. Dream Dust, Nightmare Dust, caffeine, NoMore and Phanta, with module loss, purity, heat and a process checklist.",
    ),
    "/brewing": (
        "Probably Stolen · Brewing recipes",
        "Brewing calculator for Probably Stolen. Compare yeast, berry grade and overnight profit, with ferment and aging notes.",
    ),
    "/hydroponics": (
        "Probably Stolen · Hydroponics",
        "Hydroponics calculator for Probably Stolen. Crop modules, harvest size and profit for the pawn shop grow room.",
    ),
    "/junker": (
        "Probably Stolen · Junker",
        "Junker guide for Probably Stolen. Furnace, scrap and the dump tools: flashlight, scanner and cutter, as a step checklist.",
    ),
    "/aqua": (
        "Probably Stolen · Aquafarmer",
        "Aquafarmer guide for Probably Stolen. RAS tilapia stock, breeding and butcher steps, in order.",
    ),
    "/rats": (
        "Probably Stolen · Rat Wrangler",
        "Rat wrangler guide for Probably Stolen. Cage setup, breeding, hygiene and the butcher checklist.",
    ),
    "/guns": (
        "Probably Stolen · Gunsmith",
        "Gunsmith guide for Probably Stolen. 3D print, assemble, refurbish and the permit checklist.",
    ),
}
APP_ROUTES = set(PAGE_META) - {"/"}


def html_escape(text):
    return (
        text.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


def request_origin(handler):
    host = handler.headers.get("Host", "localhost")
    proto = handler.headers.get("X-Forwarded-Proto", "http")
    return f"{proto}://{host}".rstrip("/")


def replace_tag(html, pattern, tag):
    updated, count = re.subn(pattern, tag, html, count=1, flags=re.IGNORECASE)
    if count:
        return updated
    return html.replace("</head>", tag + "</head>", 1)


def patch_index(html, route, origin):
    title, desc = PAGE_META[route]
    url = origin + route
    image = origin + "/game/hero.webp"
    title_e, desc_e, url_e, image_e = map(html_escape, (title, desc, url, image))
    html = replace_tag(html, r"<title\b[^>]*>.*?</title>", f"<title>{title_e}</title>")
    html = replace_tag(
        html,
        r'<meta\b[^>]*\bname=["\']?description["\']?[^>]*>',
        f'<meta name="description" content="{desc_e}">',
    )
    html = replace_tag(
        html,
        r'<link\b[^>]*\brel=["\']?canonical["\']?[^>]*>',
        f'<link rel="canonical" href="{url_e}">',
    )
    for prop, value in (
        ("og:title", title_e),
        ("og:description", desc_e),
        ("og:url", url_e),
        ("og:image", image_e),
    ):
        html = replace_tag(
            html,
            rf'<meta\b[^>]*\bproperty=["\']?{prop}["\']?[^>]*>',
            f'<meta property="{prop}" content="{value}">',
        )
    for name, value in (
        ("twitter:title", title_e),
        ("twitter:description", desc_e),
        ("twitter:image", image_e),
    ):
        html = replace_tag(
            html,
            rf'<meta\b[^>]*\bname=["\']?{name}["\']?[^>]*>',
            f'<meta name="{name}" content="{value}">',
        )
    ld = (
        '{"@context":"https://schema.org","@type":"WebApplication",'
        f'"name":"{title_e}","applicationCategory":"GameApplication","operatingSystem":"Web",'
        f'"isAccessibleForFree":true,"description":"{desc_e}","url":"{url_e}",'
        '"offers":{"@type":"Offer","price":"0","priceCurrency":"USD"}}'
    )
    html = replace_tag(
        html,
        r'<script\b[^>]*type=["\']application/ld\+json["\'][^>]*>.*?</script>',
        f'<script type="application/ld+json">{ld}</script>',
    )
    return html


def robots_txt(origin):
    return f"User-agent: *\nAllow: /\n\nSitemap: {origin}/sitemap.xml\n"


def sitemap_xml(origin):
    urls = "\n".join(f"  <url><loc>{html_escape(origin + path)}</loc></url>" for path in PAGE_META)
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
        f"{urls}\n</urlset>\n"
    )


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
        route = path.rstrip("/") or "/"
        name = os.path.basename(path)
        if route in PAGE_META or name in ("", "/", "index.html") or path.endswith(".html"):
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

    def send_body(self, body, content_type):
        data = body.encode("utf-8")
        saved = self.path
        if content_type.startswith("text/html"):
            self.path = "/index.html"
        self.send_response(200)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.path = saved
        self.wfile.write(data)

    def do_GET(self):
        path = self.path.split("?", 1)[0]
        route = path.rstrip("/") or "/"
        if route == "/index.html":
            route = "/"
        origin = request_origin(self)
        if route == "/robots.txt":
            self.send_body(robots_txt(origin), "text/plain; charset=utf-8")
            return
        if route == "/sitemap.xml":
            self.send_body(sitemap_xml(origin), "application/xml; charset=utf-8")
            return
        if route in PAGE_META:
            index = os.path.join(self.directory, "index.html")
            try:
                with open(index, encoding="utf-8") as fh:
                    html = fh.read()
            except OSError:
                self.send_error(404)
                return
            self.send_body(patch_index(html, route, origin), "text/html; charset=utf-8")
            return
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
