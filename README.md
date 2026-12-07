# Message Search

## Download an English MessageHub sample

Run the standard-library Python 3 fetcher from the repository root.

```sh
python3 fetch_messagehub.py /tmp/messagehub-sample --limit 2
```

If MessageHub's certificate fails verification, add `--insecure` to opt out for that run. The bypass applies only to the MessageHub HTTPS origin.

Omit `--limit` to download the full inventory. The fetcher saves the raw inventory as `inventory.json` and the combined KJV responses as `sermons/<dateCode>.json` under the output directory. Rerun the same command to refresh the inventory and reuse any parseable sermon files. A failed run reports affected date codes and exits with a nonzero status.

Run the offline tests with `python3 -m unittest discover -s tests`.

## Import downloaded sermons

Pass the download directory and the destination SQLite path to the Rust importer.

```sh
cargo run --bin import-messagehub -- /tmp/messagehub-sample /tmp/messagehub.sqlite > /tmp/messagehub-import.json
```

The importer reads `inventory.json` and `sermons/<dateCode>.json` from the download directory. The JSON report includes imported sermons, duplicate inventory entries, missing or invalid files, exclusions, and refreshes held for review. Exit status 1 means the run needs attention even though valid sermons were committed. Exit status 2 indicates a command or run-level failure.

Repeat the command to refresh the same database. If a replacement drops a previously imported paragraph or contains a duplicate paragraph number, the importer reports the offending numbers and preserves that sermon. Unchanged paragraphs retain their IDs. Corrections get new passage IDs while the old text remains readable.

See the [corpus baseline and sample results](docs/corpus-source-evaluation.md#t5-import-verification) for the pinned reconciliation inputs and observed coverage.
