# Message Search

## Download an English MessageHub sample

Run the standard-library Python 3 fetcher from the repository root.

```sh
python3 fetch_messagehub.py /tmp/messagehub-sample --limit 2
```

If MessageHub's certificate fails verification, add `--insecure` to opt out for that run. The bypass applies only to the MessageHub HTTPS origin.

Omit `--limit` to download the full inventory. The fetcher saves the raw inventory as `inventory.json` and the combined KJV responses as `sermons/<dateCode>.json` under the output directory. Rerun the same command to refresh the inventory and reuse any parseable sermon files. A failed run reports affected date codes and exits with a nonzero status.

Run the offline tests with `python3 -m unittest discover -s tests`.
