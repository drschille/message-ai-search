import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { EventEmitter, once } from "node:events";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { createBrowser } from "./browser-harness.mjs";

const serverBinary = resolve(process.env.SERVER_BINARY ?? "target/debug/serve-message-search");
const importer = resolve(process.env.IMPORTER_BINARY ?? "target/debug/import-messagehub");
const directory = mkdtempSync(join(tmpdir(), "message-search-live-"));
const database = join(directory, "sermons.sqlite");
const code = "60-0101";
const original = "🔔 Listen.\u001f\r  Keep watch.";
const correction = "🔔 Listen carefully.\u001f\r  Keep watch.";
const canonical = original.replace("\u001f\r", "\n");
const { value, until, open, submit, close } = createBrowser();
const servers = new EventEmitter();
let service;
let origin;

mkdirSync(join(directory, "sermons"));
writeFileSync(join(directory, "inventory.json"), JSON.stringify([{ dateCode: code, languageCode: "en" }]));

function importSermon(first) {
  const blocks = [first, "Listen before you reply."].map((blockText, index) => ({ blockNumber: index + 1, blockText }));
  writeFileSync(join(directory, "sermons", code + ".json"), JSON.stringify({
    sermon: { dateCode: code, languageCode: "en", title: "Keeping Watch", blocks },
  }));
  execFileSync(importer, [directory, database]);
}

function seedPublicAnnotations() {
  execFileSync("python3", ["-c", `
import sqlite3, sys
path = sys.argv[1]
with sqlite3.connect(path) as db:
    db.execute('PRAGMA foreign_keys=ON')
    passage_id, first_span, second_span = db.execute('''
        SELECT pv.id,
          (SELECT id FROM spans WHERE passage_id = pv.id ORDER BY position LIMIT 1),
          (SELECT id FROM spans WHERE passage_id = pv.id ORDER BY position LIMIT 1 OFFSET 1)
        FROM passage_versions pv
        WHERE pv.date_code = ? AND pv.passage_number = 1
    ''', ('60-0101',)).fetchone()
    db.executemany('''
      INSERT INTO annotations
        (id, passage_id, kind, span_id, start_offset, end_offset, quote, body, color,
         created_at, updated_at, owner_subject)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
    ''', [
      ('alice-note', passage_id, 'note', None, 3, 9, 'Listen', 'Alice note', None,
       '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', 'auth0|alice'),
      ('bob-highlight', passage_id, 'highlight', second_span, None, None, None, None, '#c1dbfd',
       '2026-01-02T00:00:00Z', '2026-01-02T00:00:00Z', 'auth0|bob'),
      ('legacy-note', passage_id, 'note', first_span, None, None, None, 'Legacy note', None,
       '2026-01-03T00:00:00Z', '2026-01-03T00:00:00Z', None),
    ])
`, database]);
}

async function start(port = "0") {
  service = spawn(serverBinary, [database, port], {
    cwd: directory,
    env: { ...process.env, AUTH0_DOMAIN: "", AUTH0_AUDIENCE: "", AUTH0_CLIENT_ID: "" },
    stdio: ["ignore", "pipe", "inherit"],
  });
  const lines = createInterface({ input: service.stdout });
  lines.once("line", (line) => servers.emit("ready", line));
  service.once("error", (error) => servers.emit("error", error));
  service.once("exit", (code) => {
    if (lines.listenerCount("line")) servers.emit("error", new Error(`Service stopped before startup (${code})`));
  });
  const [line] = await once(servers, "ready");
  origin = line.split(" ").at(-1);
  assert.match(origin, /^http:\/\/127\.0\.0\.1:\d+$/);
}

async function stop() {
  if (service && service.exitCode === null && service.signalCode === null) {
    const exited = once(service, "exit");
    service.kill();
    await exited;
  }
}

async function request(path, method = "GET", body) {
  const response = await fetch(origin + path, {
    method,
    headers: body === undefined ? {} : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  return { status: response.status, body: response.status === 204 ? null : await response.json() };
}

try {
  importSermon(original);
  seedPublicAnnotations();
  await start();
  const health = await request("/api/v1/health");
  assert.equal(health.status, 200);
  assert.equal((await request("/api/v1/search?q=watch")).status, 200);
  assert.equal((await request("/api/v1/search/vocabulary?term=watch")).status, 200);
  const sermon = await request("/api/v1/sermons/" + (await request("/api/v1/search?q=watch")).body.items[0].citation.sermonId);
  assert.equal(sermon.status, 200);
  const annotations = await request("/api/v1/annotations");
  assert.equal(annotations.status, 200);
  assert.deepEqual(new Set(annotations.body.map((item) => item.annotationId)), new Set(["alice-note", "bob-highlight", "legacy-note"]));
  assert.equal((await request("/api/v1/annotations", "POST", {})).status, 401);
  assert.equal((await request("/api/v1/annotations/alice-note", "PATCH", { body: "No token" })).status, 401);
  assert.equal((await request("/api/v1/annotations/alice-note", "DELETE")).status, 401);
  console.log("PASS unauthenticated network service serves public reads and rejects annotation mutations");

  const passageId = annotations.body[0].passageId;
  const session = await open(origin, `
    window.dataRequests = [];
    const actualFetch = window.fetch.bind(window);
    window.fetch = async (path, options = {}) => {
      if (path.startsWith('/api/v1/')) dataRequests.push({ path, authorization: options.headers?.Authorization });
      return actualFetch(path, options);
    };
  `);
  await until("document.querySelector('.auth-controls').hidden");
  await submit("watch");
  await until("document.querySelector('#results a')?.textContent === 'Keeping Watch'");
  await value("document.querySelector('#results a').click(); true");
  await until("document.querySelectorAll('#passages article').length === 2");
  assert.equal(await value("document.querySelector('.passage-text').textContent"), canonical);
  await until("document.querySelectorAll('.passage-annotations li').length === 3");
  assert.equal(await value("document.querySelector('.saved-annotations-list')?.children.length ?? 0"), 3);
  assert.ok((await value("dataRequests", session)).every((request) => !request.authorization));
  assert.equal(await value("document.querySelector('#saved-annotations .hint').textContent"), "Annotations are visible to anyone who can access this service.");
  await value("document.querySelector('#saved-annotations').open = true; true");
  await until("document.querySelectorAll('.saved-annotations-list a').length === 3");
  await value(`[...document.querySelectorAll('.saved-annotations-list a')].find(link => new URL(link.href).searchParams.get('annotation') === 'alice-note').click(); true`);
  await until("document.activeElement.dataset.annotationIds?.includes('alice-note')");
  assert.equal(await value("document.querySelector('article').dataset.passageId"), passageId);
  console.log("PASS signed-out browser searches, reads passages, and views annotations across owners");

  importSermon(correction);
  await value("document.querySelector('.saved-annotations-list a[href*=alice-note]').click(); true");
  await until("document.activeElement.dataset.annotationIds?.includes('alice-note')");
  await value("[...document.querySelectorAll('button')].find(button => button.textContent === 'Compare with current passage').click(); true");
  await until("document.querySelector('.comparison-text')?.textContent.includes('Listen carefully.')");
  const reloaded = await request("/api/v1/annotations?passageId=" + encodeURIComponent(passageId));
  assert.equal(reloaded.body.find((item) => item.annotationId === "alice-note").anchor.quote, "Listen");
  const unauthorized = await value(`(async () => { const response = await fetch('/api/v1/annotations/alice-note', { method: 'DELETE' }); return response.status; })()`);
  assert.equal(unauthorized, 401);
  console.log("PASS public saved notes remain attached to historic text after correction");

  const port = new URL(origin).port;
  await stop();
  await start(port);
  const fresh = await open(origin + "?" + new URLSearchParams({ passage: passageId }));
  await until("document.querySelector('#passages article') !== null", fresh);
  await until("document.querySelectorAll('.passage-annotations li').length === 3", fresh);
  assert.equal((await request("/api/v1/annotations")).body.length, 3);
  console.log("PASS public annotations persist across service restart");
} finally {
  await stop();
  await close();
  rmSync(directory, { recursive: true, force: true });
}
