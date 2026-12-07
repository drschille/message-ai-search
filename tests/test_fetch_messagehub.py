from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
import ssl
import tempfile
import unittest
from unittest.mock import patch
from urllib.error import HTTPError
from urllib.request import Request

import fetch_messagehub as app

FIXTURES = Path(__file__).parent / "fixtures"
INVENTORY = (FIXTURES / "inventory.json").read_bytes()
SERMON = (FIXTURES / "combined.json").read_bytes()


class InventoryTests(unittest.TestCase):
    def test_unique_date_codes_and_sample_limit(self):
        self.assertEqual(app.select_date_codes(INVENTORY, 2), ["47-0412", "47-1102"])
        self.assertEqual(len(app.select_date_codes(INVENTORY, None)), 3)

    def test_rejects_unsafe_date_code(self):
        with self.assertRaisesRegex(ValueError, "invalid inventory dateCode"):
            app.select_date_codes(b'[{"dateCode": "../sermon"}]', None)

    def test_cli_saves_original_inventory_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            with patch.object(app, "fetch", side_effect=[INVENTORY, SERMON]) as fetch:
                with redirect_stdout(StringIO()):
                    self.assertEqual(app.main([directory, "--limit", "1"]), 0)
            self.assertEqual(fetch.call_count, 2)
            self.assertEqual(fetch.call_args_list[0].args[0], app.INVENTORY_URL)
            self.assertEqual((Path(directory) / "inventory.json").read_bytes(), INVENTORY)

    def test_cli_help(self):
        output = StringIO()
        with redirect_stdout(output), self.assertRaises(SystemExit) as exit_info:
            app.main(["--help"])
        self.assertEqual(exit_info.exception.code, 0)
        self.assertIn("--limit", output.getvalue())


class SermonTests(unittest.TestCase):
    def test_partial_failure_and_resume(self):
        with tempfile.TemporaryDirectory() as directory:
            sermons = Path(directory) / "sermons"
            failure = HTTPError(app.INVENTORY_URL, 503, "Unavailable", {}, None)
            first = [INVENTORY, SERMON, failure, b"not JSON"]
            errors = StringIO()
            with patch.object(app, "fetch", side_effect=first):
                with redirect_stdout(StringIO()), redirect_stderr(errors):
                    self.assertEqual(app.main([directory]), 1)
            self.assertIn("Failed 47-1102", errors.getvalue())
            self.assertIn("Failed 47-1103", errors.getvalue())
            self.assertEqual(list(sermons.iterdir()), [sermons / "47-0412.json"])
            self.assertEqual((sermons / "47-0412.json").read_bytes(), SERMON)

            (sermons / "47-1103.json").write_bytes(b"invalid existing file")
            with patch.object(app, "fetch", side_effect=[INVENTORY, SERMON, SERMON]) as fetch:
                with redirect_stdout(StringIO()):
                    self.assertEqual(app.main([directory]), 0)
            self.assertEqual(
                [call.args[0] for call in fetch.call_args_list],
                [
                    app.INVENTORY_URL,
                    app.INVENTORY_URL + "/47-1102/combined/KJV",
                    app.INVENTORY_URL + "/47-1103/combined/KJV",
                ],
            )
            self.assertEqual(len(list(sermons.iterdir())), 3)
            self.assertTrue(all(path.read_bytes() == SERMON for path in sermons.iterdir()))


class TLSTests(unittest.TestCase):
    def test_default_and_explicit_bypass_contexts(self):
        for insecure, mode in [(False, ssl.CERT_REQUIRED), (True, ssl.CERT_NONE)]:
            with self.subTest(insecure=insecure):
                with patch.object(app, "HTTPSHandler") as handler:
                    app.create_opener(insecure)
                context = handler.call_args.kwargs["context"]
                self.assertEqual(context.verify_mode, mode)
                self.assertEqual(context.check_hostname, not insecure)

    def test_redirects_stay_on_messagehub_https_origin(self):
        handler = app.MessageHubRedirects()
        request = Request(app.INVENTORY_URL)
        same_origin = app.ORIGIN + "/other"
        self.assertEqual(
            handler.redirect_request(request, None, 302, "Found", {}, same_origin).full_url,
            same_origin,
        )
        for url in ["https://example.com/", "http://search.messagehub.info/", app.ORIGIN + ":8443/"]:
            with self.subTest(url=url), self.assertRaises(HTTPError):
                handler.redirect_request(request, None, 302, "Found", {}, url)
