"""Verify the skill download and local API against disposable service state."""

import argparse
from contextlib import contextmanager
import io
import json
from pathlib import Path
import re
import subprocess
import tempfile
import time
from urllib.parse import quote, urlencode
from urllib.request import ProxyHandler, Request, build_opener
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
SKILL_FILES = (
    "SKILL.md",
    "INSTALL.md",
    "references/api-v1.md",
    "references/verification.md",
)
LOCAL_HTTP = build_opener(ProxyHandler({}))


@contextmanager
def running_service(binary, workspace, database):
    with (workspace / "server.log").open("w+") as log:
        server = subprocess.Popen(
            [binary, database, "0"], cwd=workspace, stdout=log, stderr=subprocess.STDOUT
        )
        try:
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline:
                log.seek(0)
                output = log.read()
                match = re.search(r"^Message Search API at (http://127\.0\.0\.1:\d+)$", output, re.M)
                if match:
                    break
                if server.poll() is not None:
                    raise RuntimeError(output)
                time.sleep(0.05)
            else:
                raise TimeoutError("Message Search did not announce its local URL")
            yield match[1]
        finally:
            if server.poll() is None:
                server.terminate()
                try:
                    server.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.wait()


def verify_download(origin, workspace):
    route = "/downloads/message-search.zip"
    with LOCAL_HTTP.open(origin + "/", timeout=5) as response:
        assert f'href="{route}"' in response.read().decode()
    with LOCAL_HTTP.open(origin + route, timeout=5) as response:
        assert response.status == 200
        assert response.headers.get_content_type() == "application/zip"
        assert response.headers.get_content_disposition() == "attachment"
        assert response.headers.get_filename() == "message-search.zip"
        data = response.read()
    with ZipFile(io.BytesIO(data)) as archive:
        assert sorted(archive.namelist()) == sorted(f"message-search/{f}" for f in SKILL_FILES)
        archive.extractall(workspace)
    extracted = workspace / "message-search"
    for name in SKILL_FILES:
        assert (extracted / name).read_bytes() == (ROOT / "skills/message-search" / name).read_bytes()
    return extracted


def import_fixture(binaries, workspace, database, text):
    (workspace / "inventory.json").write_text(
        json.dumps([{"dateCode": "00-0000", "languageCode": "en"}]), encoding="utf-8"
    )
    sermons = workspace / "sermons"
    sermons.mkdir(exist_ok=True)
    (sermons / "00-0000.json").write_text(json.dumps({"sermon": {
        "dateCode": "00-0000", "languageCode": "en", "title": "A fictional sermon",
        "blocks": [{"blockId": 1, "blockNumber": 1, "blockText": text}],
    }}), encoding="utf-8")
    subprocess.run(
        [binaries / "import-messagehub", workspace, database],
        check=True, capture_output=True, timeout=10,
    )


def api(origin, path, *, method="GET", payload=None, status=200):
    request = Request(origin + "/api/v1" + path, method=method)
    if payload is not None:
        request.data = json.dumps(payload).encode()
        request.add_header("Content-Type", "application/json")
    with LOCAL_HTTP.open(request, timeout=5) as response:
        assert response.status == status
        if status == 204:
            assert response.read() == b""
            return None
        return json.load(response)


def verify_workflows(origin, binaries, workspace, database):
    assert api(origin, "/health") == {"status": "ok"}
    assert api(origin, "/search?" + urlencode({"q": "interrupt"}))["items"] == []
    expanded = api(origin, "/search?" + urlencode({
        "q": 'listen AND (reply OR "what to say")', "mode": "boolean",
        "limit": 100, "includeText": "true",
    }))
    assert len(expanded["items"]) == 1
    assert expanded["items"][0]["text"] == "🔔 Listen. Listen before you reply. Listen before deciding what to say."
    assert api(origin, "/search/vocabulary?" + urlencode({"term": "litsen"}))["suggestions"][0]["term"] == "listen"
    assert api(origin, "/search?" + urlencode({"q": "litsen"}))["items"] == []
    spelling_hits = api(origin, "/search?" + urlencode({"q": "listen", "limit": 100}))["items"]
    assert len(spelling_hits) == 1
    exact_quote = api(origin, "/search?" + urlencode({"q": '"Listen before you reply."'}))["items"]
    assert len(exact_quote) == 1 and exact_quote[0]["citation"]["passageId"] == expanded["items"][0]["citation"]["passageId"]
    assert api(origin, "/search?" + urlencode({"q": "meeting postponed"}))["items"] == []
    hits = api(origin, "/search?" + urlencode({"q": "listen"}))["items"]
    assert len(hits) == 1
    citation = hits[0]["citation"]
    passage_id = citation["passageId"]
    path = "/passages/" + quote(passage_id, safe="")
    filter_path = "/annotations?" + urlencode({"passageId": passage_id})
    original = api(origin, path)
    assert original["citation"] == citation and original["text"] == "🔔 Listen. Listen before you reply. Listen before deciding what to say."
    payload = {
        "passageId": passage_id, "kind": "highlight", "body": None, "color": "#FFD54F",
        "anchor": {"type": "range", "start": 3, "end": 9, "quote": "Listen"},
    }
    saved = api(origin, "/annotations", method="POST", payload=payload, status=201)
    assert api(origin, filter_path) == [saved]
    annotation_path = "/annotations/" + quote(saved["annotationId"], safe="")

    import_fixture(binaries, workspace, database, "🔔 Please Listen. Listen before you reply. Listen before deciding what to say.")
    historical = api(origin, path)
    assert historical["text"] == original["text"] and historical["spans"] == original["spans"]
    current_id = historical["currentPassageId"]
    assert current_id != passage_id
    current = api(origin, "/passages/" + quote(current_id, safe=""))
    assert current["text"] == "🔔 Please Listen. Listen before you reply. Listen before deciding what to say."
    assert api(origin, filter_path) == [saved]
    updated = api(origin, annotation_path, method="PATCH", payload={"color": "#81C784"})
    assert updated["color"] == "#81C784" and updated["anchor"] == saved["anchor"]
    assert updated["passageId"] == passage_id and updated["createdAt"] == saved["createdAt"]
    api(origin, annotation_path, method="DELETE", status=204)
    assert api(origin, filter_path) == []
    assert api(origin, "/search?" + urlencode({"q": "meeting postponed"}))["items"] == []


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bin_dir", type=Path, help="Directory containing the built Rust binaries")
    args = parser.parse_args()
    binaries = args.bin_dir.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="message-search-skill-") as directory:
        workspace = Path(directory)
        database = workspace / "test.sqlite"
        import_fixture(binaries, workspace, database, "🔔 Listen. Listen before you reply. Listen before deciding what to say.")
        with running_service(binaries / "serve-message-search", workspace, database) as origin:
            verify_download(origin, workspace)
            verify_workflows(origin, binaries, workspace, database)
    assert not workspace.exists()
    print("Verified skill download, Boolean expansion, spelling lookup, exact quotes, evidence gaps, citations, and annotations.")


if __name__ == "__main__":
    main()
