import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createBrowser } from "./browser-harness.mjs";

const { send, value, until, open, submit, close } = createBrowser();
const fixture = spawn("python3", ["browser/fixture_server.py", "--port", "0"], {
  stdio: ["ignore", "pipe", "ignore"],
});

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
      if (url.pathname.startsWith('/api/v1/')) urls.push(url.href);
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
  assert.equal(await value("document.querySelector('.reader').hidden"), true);
  assert.equal(await value("document.querySelector('#search-status').textContent"), "");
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
  assert.equal(await value("document.querySelector('.reader').hidden"), false);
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
  await value("history.go(-2); true");
  await until("document.querySelector('.reader').hidden");
  assert.equal(await value("document.querySelector('#results li') !== null"), true);
  assert.equal(await value("document.activeElement.id"), "query");
  console.log("PASS returning to search preserves results and restores search focus");
} finally {
  fixture.kill();
  await close();
}
