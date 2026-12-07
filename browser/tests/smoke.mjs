import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const binary = process.env.BROWSER_BINARY;
if (!binary) throw new Error("Set BROWSER_BINARY to a Chromium-based browser executable.");

const fixture = spawn("python3", ["browser/fixture_server.py", "--port", "0"], {
  stdio: ["ignore", "pipe", "ignore"],
});
const profile = mkdtempSync(join(tmpdir(), "message-search-smoke-"));
const browser = spawn(binary, [
  "--headless", "--disable-gpu", "--no-first-run", "--disable-background-networking",
  "--remote-debugging-pipe", `--user-data-dir=${profile}`, "about:blank",
], { stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"] });
browser.once("error", (error) => browserError = error);
let browserError;
const commands = new Map();
const sessions = [];
let id = 0;
let pending = "";
browser.stdio[4].setEncoding("utf8").on("data", chunk => {
  pending += chunk;
  const parts = pending.split("\0");
  pending = parts.pop();
  for (const part of parts) {
    const message = JSON.parse(part);
    const command = commands.get(message.id);
    if (command) {
      commands.delete(message.id);
      if (message.error) command.reject(new Error(JSON.stringify(message.error)));
      else command.resolve(message.result);
    }
  }
});
function send(method, params = {}, sessionId) {
  if (browserError) return Promise.reject(browserError);
  return new Promise((resolve, reject) => {
    const key = ++id;
    commands.set(key, { resolve, reject });
    browser.stdio[3].write(JSON.stringify({ id: key, method, params, sessionId }) + "\0");
    setTimeout(() => {
      if (commands.delete(key)) reject(new Error(`Timeout: ${method}`));
    }, 6000).unref();
  });
}
async function value(expr, session = sessions[0]) {
  const { result, exceptionDetails } = await send("Runtime.evaluate", {
    expression: expr, returnByValue: true, awaitPromise: true, userGesture: true,
  }, session);
  if (exceptionDetails) throw new Error(JSON.stringify(exceptionDetails));
  return result.value;
}
async function until(expr, session) {
  for (let n = 0; n < 100; n++) {
    if (await value(expr, session)) return;
    await new Promise(resolve => setTimeout(resolve, 30));
  }
  assert.fail(expr);
}
async function open(url, setup = "") {
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  sessions.push(sessionId);
  await send("Page.enable", {}, sessionId);
  if (setup) await send("Page.addScriptToEvaluateOnNewDocument", { source: setup }, sessionId);
  await send("Page.navigate", { url }, sessionId);
  await until("!!document.querySelector('#search-form') && document.readyState === 'complete'", sessionId);
  return sessionId;
}
async function submit(query, session) {
  await value(`document.querySelector('#query').value = ${JSON.stringify(query)}; document.querySelector('#search-form').requestSubmit(); true`, session);
}
try {
  const base = await new Promise((resolve, reject) => {
    fixture.stdout.once("data", chunk => resolve(chunk.toString().trim().split(" ").at(-1)));
    fixture.once("exit", code => reject(new Error(`fixture exited ${code}`)));
  });
  await open(base, `
    window.urls = [];
    window.paused = null;
    const actualFetch = window.fetch.bind(window);
    window.fetch = (path, options) => {
      const url = new URL(path, location.href);
      urls.push(url.href);
      if (window.blockNext) {
        window.blockNext = false;
        const response = actualFetch(path, options);
        return new Promise(resolve => { window.paused = () => resolve(response); });
      }
      if (window.failNext) {
        window.failNext = false;
        return Promise.reject(new TypeError('fixture network error'));
      }
      return actualFetch(path, options);
    };
  `);
  await value("window.blockNext = true");
  await submit('"keep watch" &');
  assert.equal(await value("document.querySelector('#search-status').textContent"), "Searching…");
  assert.equal(await value("new URL(urls[0]).searchParams.get('q')"), '"keep watch" &');
  await value("window.paused(); true");
  await until("document.querySelector('#results a')?.textContent === 'Keeping Watch'");
  assert.match(await value("document.querySelector('#results').textContent"), /60-0101.*Passage 1/s);
  await submit("nonexistent");
  await until("document.querySelector('#search-status').textContent.includes('No passages')");
  await submit('"unclosed');
  await until("document.querySelector('#search-status').textContent.includes('Close the quote')");
  await value("window.failNext = true");
  await submit("listen");
  await until("document.querySelector('#search-status').textContent.includes('Could not reach')");
  console.log("PASS search encoding, citations, loading, empty, service error, and network error");
  await submit("listen");
  await until("document.querySelectorAll('#results li').length === 10 && !document.querySelector('#next').disabled");
  await value("document.querySelector('#next').click(); true");
  await until("document.querySelectorAll('#results li').length === 1 && !document.querySelector('#previous').disabled");
  assert.equal(await value("new URL(urls.at(-1)).searchParams.get('offset')"), "10");
  assert.equal(await value("new URL(urls.at(-1)).searchParams.get('q')"), "listen");
  await value("document.querySelector('#previous').click(); true");
  await until("document.querySelectorAll('#results li').length === 10 && !document.querySelector('#next').disabled");
  await value("window.blockNext = true; document.querySelector('#next').click(); true");
  await submit("watch");
  await until("document.querySelectorAll('#results li').length === 1 && document.querySelector('#pagination').hidden");
  assert.equal(await value("new URL(urls.at(-1)).searchParams.get('offset')"), "0");
  await value("window.paused(); true");
  await new Promise(resolve => setTimeout(resolve, 150));
  assert.match(await value("document.querySelector('#results').textContent"), /Keep watch/);
  assert.equal(await value("document.querySelector('#pagination').hidden"), true);
  console.log("PASS forward/back pagination and stale page response discarded");
  await submit("listen");
  await until("document.querySelectorAll('#results li').length === 10");
  await value("window.blockNext = true; document.querySelector('#results a[href*=patience]').click(); true");
  assert.equal(await value("document.querySelector('#reader-status').textContent"), "Loading passage…");
  await value("document.querySelector('#results a[href*=watch]').click(); true");
  await until("document.querySelectorAll('#passages article').length === 2");
  assert.deepEqual(await value("[...document.querySelectorAll('#passages article')].map(a => a.dataset.passageId)"), ["watch/revised", "watch/reply"]);
  assert.equal(await value("document.querySelector('#passages [data-active=true]').dataset.passageId"), "watch/reply");
  await value("window.paused(); true");
  await new Promise(resolve => setTimeout(resolve, 150));
  assert.equal(await value("document.querySelector('#reader-heading').textContent"), "Keeping Watch");
  console.log("PASS sermon order, cited passage focus, and stale reader response discarded");
  assert.equal(await value("new URL(location.href).searchParams.get('passage')"), "watch/reply");
  const historicalId = "watch/earlier + α";
  const historical = await open(base + "?" + new URLSearchParams({ passage: historicalId }));
  const oldRendered = "document.querySelector('[data-passage-id]')?.dataset.passageId === " + JSON.stringify(historicalId);
  await until(oldRendered, historical);
  assert.equal(await value("document.querySelector('.passage-text').textContent", historical), "🔔 Listen.\n  Keep watch.");
  assert.deepEqual(await value("[...document.querySelectorAll('[data-span-id]')].map(s => s.textContent)", historical), ["🔔 Listen.", "Keep watch."]);
  await send("Page.reload", {}, historical);
  await until(oldRendered, historical);
  assert.match(await value("document.querySelector('.passage-text').textContent", historical), /🔔 Listen\./);
  const unknown = await open(base + "?passage=unknown", "");
  await until("document.querySelector('#reader-status').textContent === 'Passage not found.'", unknown);
  await submit("patience", unknown);
  await until("!!document.querySelector('#results a')", unknown);
  console.log("PASS fresh-tab historical passage lookup, reload, and recoverable 404");
  await send("Browser.grantPermissions", { origin: new URL(base).origin, permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"] });
  await send("Page.bringToFront", {}, historical);
  await value("[...document.querySelectorAll('button')].find(b => b.textContent === 'Copy passage').click(); true", historical);
  await until("document.querySelector('.copy-status').textContent === 'Passage copied.'", historical);
  assert.equal(await value("navigator.clipboard.readText()", historical), "🔔 Listen.\n  Keep watch.");
  await value("document.querySelector('.span-controls').open = true; document.querySelector('.span-controls select').value = '1'; [...document.querySelectorAll('button')].find(b => b.textContent === 'Select span').click(); true", historical);
  assert.equal(await value("window.getSelection().toString()", historical), "Keep watch.");
  await value("[...document.querySelectorAll('button')].find(b => b.textContent === 'Copy span').click(); true", historical);
  await until("document.querySelector('.copy-status').textContent === 'Span copied.'", historical);
  assert.equal(await value("navigator.clipboard.readText()", historical), "Keep watch.");
  console.log("PASS rendered Unicode gaps, native span selection, and exact clipboard content");
  const currentHref = await value("document.querySelector('[data-active=true] .passage-actions a').href");
  const current = await open(currentHref);
  await until("document.querySelector('.passage-text')?.textContent === 'Listen before you reply.'", current);
  console.log("PASS search result passage link opens in a fresh tab");
} finally {
  fixture.kill();
  await send("Browser.close").catch(() => {});
  browser.kill();
  await new Promise(resolve => setTimeout(resolve, 500));
  rmSync(profile, { recursive: true, force: true });
}
