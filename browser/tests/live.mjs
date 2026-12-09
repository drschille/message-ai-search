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
const next = "Listen before you reply.";
const canonical = original.replace("\u001f\r", "\n");
const { send, value, until, open, submit, close } = createBrowser();
const servers = new EventEmitter();
let service;
let origin;

mkdirSync(join(directory, "sermons"));
writeFileSync(join(directory, "inventory.json"), JSON.stringify([{ dateCode: code, languageCode: "en" }]));

function importSermon(first) {
  const blocks = [first, next].map((blockText, index) => ({ blockNumber: index + 1, blockText }));
  writeFileSync(join(directory, "sermons", code + ".json"), JSON.stringify({
    sermon: { dateCode: code, languageCode: "en", title: "Keeping Watch", blocks },
  }));
  execFileSync(importer, [directory, database]);
}

async function start(port = "0") {
  service = spawn(serverBinary, [database, port], { cwd: directory, stdio: ["ignore", "pipe", "inherit"] });
  const lines = createInterface({ input: service.stdout });
  const report = (line) => servers.emit("ready", line);
  const fail = (error) => servers.emit("error", error);
  lines.once("line", report);
  service.once("error", fail);
  service.once("exit", (code) => {
    if (lines.listenerCount("line")) fail(new Error(`Service stopped before startup (${code})`));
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
  assert.ok(response.ok, `${method} ${path} returned ${response.status}`);
  return response.status === 204 ? null : response.json();
}

async function click(text, parent = "document") {
  await value(`[...${parent}.querySelectorAll("button")].find(b => b.textContent === ${JSON.stringify(text)}).click(); true`);
}

try {
  importSermon(original);
  await start();
  await open(origin, `
    window.annotationRequests = [];
    window.authBootstrapComplete = false;
    const actualFetch = window.fetch.bind(window);
    window.fetch = async (path, options = {}) => {
      if (path.startsWith("/api/v1/annotations")) {
        annotationRequests.push(options.method ?? "GET");
      }
      const response = await actualFetch(path, options);
      if (path === "/auth/config") window.authBootstrapComplete = true;
      if (path === "/api/v1/annotations" && options.method === "POST" && window.loseSave) {
        window.loseSave = false;
        throw new TypeError("Simulated lost response");
      }
      return response;
    };
  `);
  await until("window.authBootstrapComplete");
  await submit("watch");
  await until("document.querySelector('#results a')?.textContent === 'Keeping Watch'");
  await value("document.querySelector('#results a').click(); true");
  await until("document.querySelectorAll('#passages article').length === 2");
  assert.equal(await value("document.querySelector('.passage-text').textContent"), canonical);
  await click("Annotate selection", "document.querySelector('article')");
  assert.match(await value("document.querySelector('.annotation-status').textContent"), /Select text/);
  await value(`
    const bodies = document.querySelectorAll('.passage-text');
    window.getSelection().setBaseAndExtent(bodies[0].querySelector('span').firstChild, 3, bodies[1].querySelector('span').firstChild, 3);
    true;
  `);
  await click("Annotate selection", "document.querySelector('article')");
  assert.match(await value("document.querySelector('.annotation-status').textContent"), /single passage/);
  assert.deepEqual(await value("annotationRequests.filter(method => method !== 'GET')"), []);
  await value(`
    const source = document.querySelectorAll('.passage-text [data-span-id]');
    window.getSelection().setBaseAndExtent(source[1].firstChild, 6, source[0].firstChild, 3);
    true;
  `);
  await click("Annotate selection", "document.querySelector('article')");
  assert.equal(await value("document.querySelector('#annotation-quote').textContent"), canonical.slice(3, canonical.indexOf('  Keep watch.') + 6));
  console.log("PASS live cross-span backward selection, Unicode, and rejected empty and cross-passage selections");
  const passageId = await value("document.querySelector('article').dataset.passageId");
  await click("Save", "document.querySelector('#annotation-editor')");
  await until("!document.querySelector('#annotation-editor').open");
  const listPath = "/api/v1/annotations?passageId=" + encodeURIComponent(passageId);
  const [highlight] = await request(listPath);
  assert.deepEqual(highlight.anchor, {
    type: "range", start: 3, end: canonical.indexOf("  Keep watch.") + 6,
    quote: canonical.slice(3, canonical.indexOf("  Keep watch.") + 6),
  });
  const passage = await request("/api/v1/passages/" + encodeURIComponent(passageId));
  const wholeSpan = await request("/api/v1/annotations", "POST", {
    passageId, kind: "highlight", anchor: { type: "span", spanId: passage.spans[1].spanId },
    body: null, color: "#c1dbfd",
  });
  const editedSession = await open(origin + "?" + new URLSearchParams({ passage: passageId }));
  await until("document.querySelectorAll('.passage-annotations li').length === 2", editedSession);
  assert.equal(await value("document.querySelector('.passage-text').textContent", editedSession), canonical);
  assert.ok(await value("Array.from(document.querySelectorAll('.annotation-anchor')).some(node => node.dataset.annotationIds.trim().includes(' '))", editedSession));
  await value("document.querySelectorAll('.passage-annotations li')[1].querySelector('button').click(); true", editedSession);
  await value("document.querySelector('#annotation-color').value = '#a4d7bc'; document.querySelector('#annotation-form').requestSubmit(); true", editedSession);
  await until("!document.querySelector('#annotation-editor').open", editedSession);
  const edited = await request(listPath);
  assert.equal(edited[0].color, highlight.color);
  assert.deepEqual(edited[1].anchor, wholeSpan.anchor);
  assert.equal(edited[1].color, "#a4d7bc");

  await value(`
    const first = document.querySelector('.passage-text [data-span-id]').firstChild;
    window.getSelection().setBaseAndExtent(first, 0, first, 3);
    true;
  `);
  await click("Annotate selection", "document.querySelector('article')");
  await value(`
    const kind = document.querySelector('#annotation-kind');
    kind.value = 'note';
    kind.dispatchEvent(new Event('change'));
    document.querySelector('#annotation-note').value = '   ';
    document.querySelector('#annotation-form').requestSubmit();
    true;
  `);
  await until("!document.querySelector('#save-annotation').disabled");
  assert.ok(await value("document.querySelector('#annotation-editor').open"));
  assert.equal(await value("document.querySelector('#annotation-note').value"), "   ");
  assert.equal((await request(listPath)).length, 2);
  await value(`
    document.querySelector('#annotation-note').value = 'Saved after an interrupted response';
    window.loseSave = true;
    document.querySelector('#annotation-form').requestSubmit();
    true;
  `);
  await until("document.querySelector('#annotation-status').textContent.includes('matching annotation is saved')");
  assert.equal(await value("document.querySelector('#annotation-note').value"), "Saved after an interrupted response");
  assert.deepEqual(await value("annotationRequests.slice(-2)"), ["POST", "GET"]);
  assert.equal((await request(listPath)).length, 3);
  await click("Cancel", "document.querySelector('#annotation-editor')");
  await value("document.querySelectorAll('.passage-annotations li')[1].querySelectorAll('button')[1].click(); true");
  await until("document.querySelectorAll('.passage-annotations li').length === 2");
  assert.ok((await request(listPath)).every(item => item.annotationId !== wholeSpan.annotationId));
  console.log("PASS live saves, overlapping annotation rendering, edits, retained rejected draft, and lost response reconciliation");

  const notes = await request(listPath);
  const note = notes.find(item => item.kind === "note");
  importSermon(correction);
  await value("document.querySelector('#saved-annotations').open = true; true");
  await until("document.querySelectorAll('.saved-annotations-list a').length === 2");
  await value(`[...document.querySelectorAll('.saved-annotations-list a')].find(link =>
      new URL(link.href).searchParams.get("annotation") === ${JSON.stringify(note.annotationId)}).click(); true`);
  await until(`document.activeElement.dataset.annotationIds?.includes(${JSON.stringify(note.annotationId)})`);
  assert.equal(await value("document.querySelector('.passage-text').textContent"), canonical);
  assert.equal(await value("document.querySelector('article').dataset.passageId"), passageId);
  await click("Compare with current passage");
  await until("document.querySelector('.comparison-text')?.textContent.includes('Listen carefully.')");
  assert.equal(await value("document.querySelector('.passage-text').textContent"), canonical);
  assert.deepEqual((await request(listPath)).find(item => item.annotationId === note.annotationId).anchor, note.anchor);

  const old = await request("/api/v1/passages/" + encodeURIComponent(passageId));
  execFileSync("python3", ["-c", `
import sqlite3, sys
with sqlite3.connect(sys.argv[1]) as db:
    db.execute('DELETE FROM passage_search WHERE passage_id = ?', (sys.argv[2],))
    db.execute('UPDATE logical_passages SET current_version_id = NULL WHERE current_version_id = ?', (sys.argv[2],))
`, database, old.currentPassageId]);
  const retiredSession = await open(origin + "?" + new URLSearchParams({ passage: passageId, annotation: note.annotationId }));
  await until("document.querySelector('.version-comparison')?.textContent.includes('This passage has no current version.')", retiredSession);
  assert.equal(await value("document.querySelector('.passage-text').textContent", retiredSession), canonical);
  await until(`document.activeElement.dataset.annotationIds?.includes(${JSON.stringify(note.annotationId)})`, retiredSession);
  assert.deepEqual((await request(listPath)).find(item => item.annotationId === note.annotationId).anchor, note.anchor);
  console.log("PASS saved annotation reopens exact historic anchor, comparison offers current text, and retired passage stays readable");

  await value("document.querySelectorAll('.passage-annotations li')[1].querySelector('button').click(); true");
  await value("document.querySelector('#annotation-note').value = 'Edited historical note'; document.querySelector('#annotation-form').requestSubmit(); true");
  await until("!document.querySelector('#annotation-editor').open");
  await value("document.querySelector('.passage-annotations li button').click(); true");
  await value("document.querySelector('#annotation-color').value = '#b9c9a1'; document.querySelector('#annotation-form').requestSubmit(); true");
  await until("!document.querySelector('#annotation-editor').open");
  await send("Page.reload", {}, retiredSession);
  await until("document.querySelector('.passage-annotations')?.textContent.includes('Edited historical note')", retiredSession);
  await request(listPath);

  const port = new URL(origin).port;
  await stop();
  await start(port);
  const freshSession = await open(origin, `
    window.authBootstrapComplete = false;
    const actualFetch = window.fetch.bind(window);
    window.fetch = async (...args) => {
      const response = await actualFetch(...args);
      if (args[0] === "/auth/config") window.authBootstrapComplete = true;
      return response;
    };
  `);
  await until("window.authBootstrapComplete", freshSession);
  await value("document.querySelector('#saved-annotations').open = true; true", freshSession);
  await until("document.querySelectorAll('.saved-annotations-list a').length === 2", freshSession);
  await value("[...document.querySelectorAll('.saved-annotations-list a')].find(link => link.textContent === 'Edited historical note').click(); true", freshSession);
  await until("document.querySelector('.passage-annotations')?.textContent.includes('Edited historical note')", freshSession);
  assert.ok(await value("Array.from(document.querySelectorAll('.annotation-anchor')).some(node => node.style.backgroundColor === 'rgb(185, 201, 161)')", freshSession));
  const persisted = await request(listPath);
  assert.equal(persisted[0].color, "#b9c9a1");
  assert.equal(persisted[1].body, "Edited historical note");
  for (const count of [1, 0]) {
    await value("document.querySelector('.passage-annotations li button:last-child').click(); true", freshSession);
    await until(`document.querySelectorAll('.passage-annotations li').length === ${count}`, freshSession);
  }
  assert.equal(await value("document.querySelector('#saved-status').textContent", freshSession), "No saved annotations.");
  assert.deepEqual(await request("/api/v1/annotations"), []);
  await send("Page.reload", {}, freshSession);
  await until("document.querySelector('.passage-text') !== null", freshSession);
  assert.equal(await value("document.querySelectorAll('.passage-annotations li').length", freshSession), 0);
  console.log("PASS note and highlight edits persisted across reload and service restart, and deletions stayed deleted");


} finally {
  await stop();
  await close();
  rmSync(directory, { recursive: true, force: true });
}
