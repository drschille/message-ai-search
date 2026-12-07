"""Download the English MessageHub sermon corpus as raw JSON."""

import argparse
from http.client import HTTPException
import json
from pathlib import Path
import re
import ssl
import sys
from tempfile import NamedTemporaryFile
from urllib.error import HTTPError
from urllib.parse import quote, urlsplit
from urllib.request import HTTPSHandler, HTTPRedirectHandler, build_opener

ORIGIN = "https://search.messagehub.info"
INVENTORY_URL = f"{ORIGIN}/api/languages/en/sermons"
TIMEOUT_SECONDS = 30


def is_messagehub_url(url):
    parts = urlsplit(url)
    return (
        parts.scheme == "https"
        and parts.hostname == "search.messagehub.info"
        and parts.port in (None, 443)
        and parts.username is None
        and parts.password is None
    )


class MessageHubRedirects(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        if not is_messagehub_url(newurl):
            raise HTTPError(req.full_url, code, "redirect leaves MessageHub HTTPS origin", headers, fp)
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def create_opener(insecure):
    context = ssl.create_default_context()
    if insecure:
        context.check_hostname = False
        context.verify_mode = ssl.CERT_NONE
    return build_opener(HTTPSHandler(context=context), MessageHubRedirects())


def fetch(url, opener):
    if not is_messagehub_url(url):
        raise ValueError("expected the MessageHub HTTPS origin")
    with opener.open(url, timeout=TIMEOUT_SECONDS) as response:
        return response.read()


def select_date_codes(payload, limit):
    entries = json.loads(payload)
    if not isinstance(entries, list):
        raise ValueError("expected the sermon inventory to be a JSON array")
    codes = {}
    for entry in entries:
        code = entry.get("dateCode") if isinstance(entry, dict) else None
        if not isinstance(code, str) or not re.fullmatch(r"[0-9A-Za-z-]+", code):
            raise ValueError(f"invalid inventory dateCode: {code!r}")
        codes[code] = None
    return list(codes)[:limit]


def atomic_write(path, payload):
    temporary = NamedTemporaryFile(dir=path.parent, delete=False)
    temporary_path = Path(temporary.name)
    try:
        with temporary:
            temporary.write(payload)
        temporary_path.replace(path)
    finally:
        temporary_path.unlink(missing_ok=True)


def download_sermons(directory, codes, opener):
    failed = 0
    for code in codes:
        path = directory / f"{code}.json"
        try:
            try:
                json.loads(path.read_bytes())
            except (FileNotFoundError, ValueError):
                url = f"{INVENTORY_URL}/{quote(code, safe='')}/combined/KJV"
                payload = fetch(url, opener)
                json.loads(payload)
                atomic_write(path, payload)
                print(f"Downloaded {code}")
            else:
                print(f"Reused {code}")
        except (OSError, ValueError, HTTPException) as error:
            failed += 1
            print(f"Failed {code}: {error}", file=sys.stderr)
    print(f"{len(codes) - failed}/{len(codes)} sermons available")
    return int(failed > 0)


def positive_int(value):
    number = int(value)
    if number < 1:
        raise argparse.ArgumentTypeError("must be a positive integer")
    return number


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="directory for downloaded JSON")
    parser.add_argument("--limit", type=positive_int, help="maximum unique sermons to select")
    parser.add_argument(
        "--insecure", action="store_true", help="skip certificate verification for MessageHub"
    )
    args = parser.parse_args(argv)

    if args.insecure:
        print("TLS certificate verification is disabled for MessageHub for this run.", file=sys.stderr)

    try:
        opener = create_opener(args.insecure)
        inventory = fetch(INVENTORY_URL, opener)
        codes = select_date_codes(inventory, args.limit)
        args.output.mkdir(parents=True, exist_ok=True)
        atomic_write(args.output / "inventory.json", inventory)
        sermons = args.output / "sermons"
        sermons.mkdir(exist_ok=True)
    except (OSError, ValueError, HTTPException) as error:
        print(f"Inventory failed: {error}", file=sys.stderr)
        return 1

    print(f"Selected {len(codes)} sermons")
    return download_sermons(sermons, codes, opener)


if __name__ == "__main__":
    sys.exit(main())
