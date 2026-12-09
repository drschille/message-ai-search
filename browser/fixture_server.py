"""Run the local browser demo with fictional, read-only API responses."""

import argparse
import json
import re
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, unquote, urlsplit

ASSETS = {
    "/": ("index.html", "text/html; charset=utf-8"),
    "/reader.css": ("reader.css", "text/css; charset=utf-8"),
    "/reader.js": ("reader.js", "text/javascript; charset=utf-8"),
}


def utf16_length(text):
    return len(text.encode("utf-16-le")) // 2


def passage(sermon_id, title, date_code, passage_id, number, parts, gaps=()):
    text = ""
    spans = []
    for position, part in enumerate(parts):
        start = utf16_length(text)
        text += part
        spans.append({"spanId": f"span-{position + 1}", "start": start, "end": utf16_length(text)})
        if position < len(gaps):
            text += gaps[position]
    return {
        "citation": {
            "sermonId": sermon_id, "passageId": passage_id, "title": title,
            "dateCode": date_code, "passageNumber": number,
        },
        "text": text,
        "spans": spans,
    }


OLD = passage(
    "watch", "Keeping Watch", "60-0101", "watch/earlier + α", 1,
    ["🔔 Listen.", "Keep watch."], ["\n  "],
)
CURRENT = [
    passage(
        "watch", "Keeping Watch", "60-0101", "watch/revised", 1,
        ["🔔 Listen carefully.", "Keep watch."], ["\n  "],
    ),
    passage(
        "watch", "Keeping Watch", "60-0101", "watch/reply", 2,
        ["Listen before you reply."],
    ),
    passage(
        "patience", "Learning Patience", "60-0102", "patience", 1,
        ["Listen with patience."],
    ),
]
CURRENT.extend(
    passage("patience", "Learning Patience", "60-0102", f"patience/{number:02}", number, [text])
    for number, text in enumerate(
        [
            "Listen when a neighbor asks for help.",
            "Listen before deciding what to say.",
            "Take time to listen when a story is difficult.",
            "Listen closely to the question.",
            "A quiet room makes it easier to listen.",
            "Listen to the whole account.",
            "Listen again when a detail is unclear.",
            "We learn patience when we listen.",
        ],
        start=2,
    )
)
PASSAGES = {entry["citation"]["passageId"]: entry for entry in [*CURRENT, OLD]}


def tokens(text):
    return re.findall(r"[^\W_]+", text.casefold())


def search(params):
    query = params.get("q", [""])[0]
    if not query.strip():
        raise ValueError("Enter one or more search terms.")
    if query.count('"') % 2:
        raise ValueError("Close the quote around the search phrase.")
    limit = int(params.get("limit", ["20"])[0])
    offset = int(params.get("offset", ["0"])[0])
    if not 1 <= limit <= 100 or offset < 0:
        raise ValueError("Invalid page size or offset.")
    chunks = query.split('"')
    terms = [word for chunk in chunks[::2] for word in tokens(chunk)]
    phrases = [tokens(chunk) for chunk in chunks[1::2]]
    items = []
    for entry in CURRENT:
        words = tokens(entry["text"])
        phrase_matches = all(
            any(words[i:i + len(phrase)] == phrase for i in range(len(words)))
            for phrase in phrases
        )
        if (terms or phrases) and all(term in words for term in terms) and phrase_matches:
            items.append({"citation": entry["citation"], "snippet": entry["text"]})
    items.sort(key=lambda entry: entry["citation"]["passageId"])
    page = items[offset:offset + limit]
    next_offset = offset + len(page)
    return {"items": page, "limit": limit, "offset": offset,
            "nextOffset": next_offset if next_offset < len(items) else None}


class DemoHandler(BaseHTTPRequestHandler):
    def send_body(self, status, content_type, content):
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(content)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(content)

    def send_json(self, status, data):
        self.send_body(status, "application/json", json.dumps(data).encode("utf-8"))

    def send_api_error(self, status, code, message):
        self.send_json(status, {"error": {"code": code, "message": message}})

    def do_GET(self):
        url = urlsplit(self.path)
        if url.path in ASSETS:
            filename, content_type = ASSETS[url.path]
            content = Path(__file__).with_name(filename).read_bytes()
            if url.path == "/":
                content = content.replace(b"<body>", b'<body class="fixture-demo">', 1)
            self.send_body(200, content_type, content)
            return
        if url.path == "/api/v1/health":
            self.send_json(200, {"status": "ok"})
            return
        if url.path == "/auth/config":
            self.send_json(200, None)
            return
        if url.path == "/api/v1/annotations":
            self.send_json(200, [])
            return
        if url.path == "/api/v1/search":
            try:
                page = search(parse_qs(url.query, keep_blank_values=True))
            except ValueError as error:
                self.send_api_error(400, "invalid_request", str(error))
            else:
                self.send_json(200, page)
            return
        route = re.fullmatch(r"/api/v1/(sermons|passages)/([^/]+)", url.path)
        if route:
            resource, raw_id = route.groups()
            identifier = unquote(raw_id)
            if resource == "passages" and identifier in PASSAGES:
                self.send_json(200, PASSAGES[identifier])
                return
            if resource == "sermons":
                entries = [item for item in CURRENT if item["citation"]["sermonId"] == identifier]
                if entries:
                    citation = entries[0]["citation"]
                    self.send_json(200, {
                        "sermonId": identifier, "title": citation["title"],
                        "dateCode": citation["dateCode"], "passages": entries,
                    })
                    return
        self.send_api_error(404, "not_found", "Resource not found.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8987)
    options = parser.parse_args()
    with ThreadingHTTPServer(("127.0.0.1", options.port), DemoHandler) as server:
        print(f"Browser demo at http://127.0.0.1:{server.server_port}/", flush=True)
        server.serve_forever()


if __name__ == "__main__":
    main()
