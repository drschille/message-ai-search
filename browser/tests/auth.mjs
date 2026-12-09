import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createBrowser } from "./browser-harness.mjs";

const { value, until, open, submit, close } = createBrowser();
const fixture = spawn("python3", ["browser/fixture_server.py", "--port", "0"], { stdio: ["ignore", "pipe", "inherit"] });

try {
  const base = await new Promise((resolve, reject) => {
    fixture.stdout.once("data", chunk => resolve(chunk.toString().trim().split(" ").at(-1)));
    fixture.once("exit", code => reject(new Error(`fixture exited ${code}`)));
  });
  const signedOut = await open(base, `
    window.apiRequests = [];
    window.loginRequested = false;
    window.logoutRequested = false;
    window.auth0 = {
      createAuth0Client: async () => ({
        isAuthenticated: async () => false,
        getTokenSilently: async () => 'test-token',
        loginWithRedirect: async () => { window.loginRequested = true; },
        logout: async (options) => { window.logoutRequested = options; },
      }),
    };
    window.fetch = async (path, options = {}) => {
      if (path === '/auth/config') return new Response(JSON.stringify({ domain: 'tenant.example', audience: 'api', clientId: 'client' }));
      if (path.startsWith('/api/v1/')) apiRequests.push({ path, authorization: options.headers?.Authorization });
      return new Response(JSON.stringify({ items: [], limit: 10, offset: 0, nextOffset: null }));
    };
  `);
  await until("document.querySelector('#auth-status').textContent.includes('Sign in')", signedOut);
  await submit("faith", signedOut);
  await new Promise(resolve => setTimeout(resolve, 80));
  assert.deepEqual(await value("apiRequests", signedOut), []);
  await value("document.querySelector('#sign-in').click(); true", signedOut);
  assert.equal(await value("loginRequested", signedOut), true);
  console.log("PASS signed-out Auth0 session issues no data API requests and offers Universal Login");

  const signedIn = await open(base, `
    window.apiRequests = [];
    window.logoutRequested = false;
    window.auth0 = {
      createAuth0Client: async (options) => {
        window.authOptions = options;
        return {
          isAuthenticated: async () => true,
          getTokenSilently: async () => 'test-token',
          loginWithRedirect: async () => {},
          logout: async (options) => { window.logoutRequested = options; },
        };
      },
    };
    window.fetch = async (path, options = {}) => {
      if (path === '/auth/config') return new Response(JSON.stringify({ domain: 'tenant.example', audience: 'api', clientId: 'client' }));
      if (path.startsWith('/api/v1/')) apiRequests.push({ path, method: options.method ?? 'GET', authorization: options.headers?.Authorization });
      if (path.startsWith('/api/v1/search')) return new Response(JSON.stringify({ items: [{ citation: { sermonId: 'sermon', passageId: 'passage', title: 'Keeping Watch', dateCode: '60-0101', passageNumber: 1 }, snippet: 'Attend.' }], limit: 10, offset: 0, nextOffset: null }));
      if (path === '/api/v1/sermons/sermon') return new Response(JSON.stringify({ sermonId: 'sermon', title: 'Keeping Watch', dateCode: '60-0101', passages: [{ citation: { sermonId: 'sermon', passageId: 'passage', title: 'Keeping Watch', dateCode: '60-0101', passageNumber: 1 }, text: 'Attend.', spans: [{ spanId: 'span1', start: 0, end: 7 }] }] }));
      if (path === '/api/v1/annotations' && options.method === 'POST') {
        const payload = JSON.parse(options.body);
        return new Response(JSON.stringify({ annotationId: 'saved-1', ...payload, createdAt: '2026-01-01T00:00:00Z', updatedAt: '2026-01-01T00:00:00Z' }), { status: 201 });
      }
      if (path.startsWith('/api/v1/annotations')) return new Response(JSON.stringify([]));
      return new Response(JSON.stringify({ error: { code: 'not_found', message: 'Not found' } }), { status: 404 });
    };
  `);
  await until("document.querySelector('#auth-status').textContent === 'Signed in'", signedIn);
  await submit("faith", signedIn);
  await until("apiRequests.some(request => request.path.startsWith('/api/v1/search'))", signedIn);
  await value("document.querySelector('#results a').click(); true", signedIn);
  await until("document.querySelectorAll('#passages article').length === 1", signedIn);
  await value("const body = document.querySelector('.passage-text'); const range = document.createRange(); range.selectNodeContents(body); const selection = window.getSelection(); selection.removeAllRanges(); selection.addRange(range); true", signedIn);
  await value("[...document.querySelectorAll('button')].find(button => button.textContent === 'Annotate selection').click(); true", signedIn);
  await value("document.querySelector('#annotation-kind').value = 'note'; document.querySelector('#annotation-kind').dispatchEvent(new Event('change')); document.querySelector('#annotation-note').value = 'Saved through Auth0'; document.querySelector('#annotation-form').requestSubmit(); true", signedIn);
  await until("!document.querySelector('#annotation-editor').open", signedIn);
  const requests = await value("apiRequests", signedIn);
  assert.ok(requests.length);
  assert.ok(requests.every(request => request.authorization === "Bearer test-token"));
  assert.ok(requests.some(request => request.path.startsWith('/api/v1/sermons/')));
  assert.ok(requests.some(request => request.path === '/api/v1/annotations'));
  assert.ok(requests.some(request => request.method === 'POST' && request.path === '/api/v1/annotations'));
  await value("document.querySelector('#sign-out').click(); true", signedIn);
  assert.equal((await value("logoutRequested", signedIn)).logoutParams.returnTo, new URL(base).origin);
  const options = await value("authOptions", signedIn);
  assert.equal(options.authorizationParams.audience, "api");
  assert.equal(options.authorizationParams.redirect_uri, new URL(base).origin);
  console.log("PASS signed-in search, reading, annotation, bearer tokens, and logout");
} finally {
  fixture.kill();
  await close();
}
