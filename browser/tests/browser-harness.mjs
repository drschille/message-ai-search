import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

export function createBrowser() {
  const binary = process.env.BROWSER_BINARY;
  if (!binary) throw new Error("Set BROWSER_BINARY to a Chromium-based browser executable.");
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
  async function close() {
    await send("Browser.close").catch(() => {});
    browser.kill();
    await new Promise(resolve => setTimeout(resolve, 500));
    rmSync(profile, { recursive: true, force: true });
  }
  return { send, value, until, open, submit, close };
}
