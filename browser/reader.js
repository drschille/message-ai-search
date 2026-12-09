const form = document.querySelector("#search-form");
const queryInput = document.querySelector("#query");
const results = document.querySelector("#results");
const searchStatus = document.querySelector("#search-status");
const pagination = document.querySelector("#pagination");
const previous = document.querySelector("#previous");
const next = document.querySelector("#next");
const PAGE_SIZE = 10;
const reader = document.querySelector(".reader");
const readerHeading = document.querySelector("#reader-heading");
const readerDate = document.querySelector("#reader-date");
const readerStatus = document.querySelector("#reader-status");
const passageList = document.querySelector("#passages");
const authControls = document.querySelector(".auth-controls");
const authStatus = document.querySelector("#auth-status");
const signIn = document.querySelector("#sign-in");
const signOut = document.querySelector("#sign-out");
let authConfig = null;
let authClient = null;
let authReady = false;
let authenticated = false;
let authFailed = false;

class ApiError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

async function readApi(path, method = "GET", body) {
  const headers = { Accept: "application/json" };
  const options = { method, headers };
  if (method !== "GET" && !await requireAuthentication()) {
    throw new ApiError(401, authConfig
      ? "Sign in to change annotations."
      : "Annotation changes require Auth0 sign-in, but this service has no Auth0 configuration.");
  }
  if (method !== "GET" && authClient) headers.Authorization = `Bearer ${await authClient.getTokenSilently()}`;
  if (body !== undefined) {
    headers["Content-Type"] = "application/json";
    options.body = JSON.stringify(body);
  }
  const response = await fetch(path, options);
  if (!response.ok) {
    const payload = await response.json().catch(() => null);
    throw new ApiError(response.status, payload?.error?.message ?? "The server returned an error.");
  }
  return response.status === 204 ? null : response.json();
}

function updateAuthControls() {
  if (!authConfig) return;
  authControls.hidden = false;
  signIn.hidden = authenticated;
  signOut.hidden = !authenticated;
  authStatus.textContent = authenticated ? "Signed in" : "Sign in to save annotations.";
}

async function loadAuthSdk() {
  if (window.auth0?.createAuth0Client) return;
  await new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src = "https://cdn.auth0.com/js/auth0-spa-js/2.30/auth0-spa-js.production.js";
    script.onload = resolve;
    script.onerror = () => reject(new Error("Auth0 browser library could not be loaded."));
    document.head.append(script);
  });
}

async function requireAuthentication() {
  if (!authReady || !authConfig || !authClient || !authenticated) {
    if (authConfig) {
      authControls.hidden = false;
      authStatus.textContent = "Sign in to save annotations.";
      signIn.hidden = false;
    }
    return false;
  }
  return true;
}

async function initializeAuthentication() {
  try {
    const response = await fetch("/auth/config", { headers: { Accept: "application/json" } });
    if (!response.ok) throw new Error("Authentication settings could not be loaded.");
    authConfig = await response.json();
    if (authConfig) {
      await loadAuthSdk();
      authClient = await window.auth0.createAuth0Client({
        domain: authConfig.domain,
        clientId: authConfig.clientId,
        authorizationParams: { audience: authConfig.audience, redirect_uri: location.origin },
      });
      if (location.search.includes("code=") && location.search.includes("state=")) {
        const result = await authClient.handleRedirectCallback();
        history.replaceState(null, "", result.appState?.targetUrl ?? "/");
      }
      authenticated = await authClient.isAuthenticated();
    }
  } catch (error) {
    authFailed = true;
    authStatus.textContent = error.message || "Authentication setup failed.";
    authControls.hidden = false;
  } finally {
    authReady = true;
    if (!authFailed) updateAuthControls();
    openLocation();
  }
}

signIn.addEventListener("click", () => {
  if (authClient) void authClient.loginWithRedirect({
    appState: { targetUrl: location.href },
  });
});

signOut.addEventListener("click", () => {
  if (authClient) void authClient.logout({ logoutParams: { returnTo: location.origin } });
});

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

function passageLink(passageId, annotationId) {
  const params = new URLSearchParams({ passage: passageId });
  if (annotationId) params.set("annotation", annotationId);
  return `/?${params}`;
}

function renderResults(items) {
  results.replaceChildren(...items.map(({ citation, snippet }) => {
    const item = element("li");
    const link = element("a", citation.title);
    link.href = passageLink(citation.passageId);
    link.addEventListener("click", (event) => {
      if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      void openCitation(citation);
    });
    item.append(
      link,
      element("p", `${citation.dateCode} · Passage ${citation.passageNumber}`, "citation"),
      element("p", snippet, "snippet"),
    );
    return item;
  }));
}

let searchRequest = 0;
let activePage = null;

function renderPagination() {
  const hasPrevious = Boolean(activePage?.previousOffsets.length);
  const hasNext = activePage?.nextOffset != null;
  pagination.hidden = !hasPrevious && !hasNext;
  previous.disabled = !hasPrevious;
  next.disabled = !hasNext;
}

async function search(query, offset, previousOffsets) {
  const request = ++searchRequest;
  previous.disabled = true;
  next.disabled = true;
  searchStatus.textContent = "Searching…";
  const params = new URLSearchParams({ q: query, limit: PAGE_SIZE, offset });
  try {
    const page = await readApi(`/api/v1/search?${params}`);
    if (request !== searchRequest) return;
    activePage = { query, offset, previousOffsets, nextOffset: page.nextOffset };
    renderResults(page.items);
    searchStatus.textContent = page.items.length
      ? `Showing results ${offset + 1}–${offset + page.items.length}.`
      : "No passages match this search.";
  } catch (error) {
    if (request !== searchRequest) return;
    searchStatus.textContent = error instanceof ApiError
      ? `Search failed. ${error.message}`
      : "Could not reach the search service. Try again.";
  } finally {
    if (request === searchRequest) renderPagination();
  }
}

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const query = queryInput.value.trim();
  if (query) {
    activePage = null;
    results.replaceChildren();
    renderPagination();
    void search(query, 0, []);
  } else {
    queryInput.value = "";
    queryInput.reportValidity();
  }
});

next.addEventListener("click", () => {
  if (!activePage || activePage.nextOffset == null) return;
  const { query, offset, previousOffsets, nextOffset } = activePage;
  void search(query, nextOffset, [...previousOffsets, offset]);
});

previous.addEventListener("click", () => {
  if (!activePage?.previousOffsets.length) return;
  const { query, previousOffsets } = activePage;
  void search(query, previousOffsets.at(-1), previousOffsets.slice(0, -1));
});

let readerRequest = 0;
let passageViews = [];
const editor = document.querySelector("#annotation-editor");
const annotationForm = document.querySelector("#annotation-form");
const annotationHeading = document.querySelector("#annotation-heading");
const annotationQuote = document.querySelector("#annotation-quote");
const annotationKind = document.querySelector("#annotation-kind");
const kindField = document.querySelector("#annotation-kind-field");
const annotationColor = document.querySelector("#annotation-color");
const colorField = document.querySelector("#annotation-color-field");
const annotationNote = document.querySelector("#annotation-note");
const noteField = document.querySelector("#annotation-note-field");
const annotationStatus = document.querySelector("#annotation-status");
const saveAnnotation = document.querySelector("#save-annotation");
const refreshAfterSave = document.querySelector("#refresh-after-save");
let draft = null;
let records = [];
let annotationRequest = 0;
const savedAnnotations = document.querySelector("#saved-annotations");
const savedList = savedAnnotations.querySelector("ul");
const savedStatus = document.querySelector("#saved-status");

function captureSelection(body, text) {
  const selection = window.getSelection();
  if (!selection?.rangeCount || selection.isCollapsed) {
    throw new Error("Select text in this passage first.");
  }
  const range = selection.getRangeAt(0);
  if (!body.contains(range.startContainer) || !body.contains(range.endContainer)) {
    throw new Error("Select text within a single passage.");
  }
  const prefix = document.createRange();
  prefix.selectNodeContents(body);
  prefix.setEnd(range.startContainer, range.startOffset);
  const start = prefix.toString().length;
  prefix.setEnd(range.endContainer, range.endOffset);
  const end = prefix.toString().length;
  const splitsPair = (offset) => /[\uD800-\uDBFF]/.test(text[offset - 1] ?? "")
    && /[\uDC00-\uDFFF]/.test(text[offset] ?? "");
  if (end <= start || splitsPair(start) || splitsPair(end)) {
    throw new Error("Select complete characters within this passage.");
  }
  return { type: "range", start, end, quote: text.slice(start, end) };
}

function updateEditorFields() {
  const isNote = annotationKind.value === "note";
  noteField.hidden = !isNote;
  annotationNote.required = isNote;
  colorField.hidden = isNote;
}

function openEditor(view, anchor, annotation = null) {
  draft = { view, anchor, annotation };
  annotationHeading.textContent = annotation ? "Edit annotation" : "Save annotation";
  annotationQuote.textContent = view.passage.text.slice(anchor.start, anchor.end);
  kindField.hidden = Boolean(annotation);
  annotationKind.value = annotation?.kind ?? "highlight";
  annotationColor.value = annotation?.color ?? "#ffd54f";
  annotationNote.value = annotation?.body ?? "";
  annotationStatus.textContent = "";
  refreshAfterSave.hidden = true;
  saveAnnotation.disabled = false;
  updateEditorFields();
  editor.showModal();
}

annotationKind.addEventListener("change", updateEditorFields);
document.querySelector("#cancel-annotation").addEventListener("click", () => editor.close());
editor.addEventListener("close", () => {
  if (!editor.open) draft = null;
});

function annotationPath(id) {
  return `/api/v1/annotations/${encodeURIComponent(id)}`;
}

function annotationRange(record, passage) {
  const range = record.anchor.type === "span"
    ? passage.spans.find((span) => span.spanId === record.anchor.spanId)
    : record.anchor;
  if (!range || range.start < 0 || range.end > passage.text.length || range.start >= range.end) return null;
  return { start: range.start, end: range.end };
}

function renderTranscript(view, anchored) {
  const { body, passage, sourceSpans, anchorNodes } = view;
  body.replaceChildren();
  sourceSpans.length = 0;
  anchorNodes.clear();

  function appendSegment(container, start, end) {
    const related = anchored.filter(({ range }) => range.start < end && range.end > start);
    const splits = new Set([start, end]);
    for (const { range } of related) {
      splits.add(Math.max(start, range.start));
      splits.add(Math.min(end, range.end));
    }
    const boundaries = [...splits].sort((a, b) => a - b);
    for (let index = 1; index < boundaries.length; index++) {
      const left = boundaries[index - 1];
      const right = boundaries[index];
      const text = passage.text.slice(left, right);
      const active = related.filter(({ range }) => range.start <= left && range.end >= right);
      if (!active.length) {
        container.append(document.createTextNode(text));
        continue;
      }
      const mark = element("span", text, "annotation-anchor");
      mark.dataset.annotationIds = active.map(({ record }) => record.annotationId).join(" ");
      const colors = active
        .filter(({ record }) => record.kind === "highlight")
        .map(({ record }) => record.color)
        .filter((color) => /^#[0-9a-f]{6}$/i.test(color));
      if (colors.length === 1) mark.style.backgroundColor = colors[0];
      if (colors.length > 1) {
        const stops = colors.map((color, index) =>
          `${color} ${100 * index / colors.length}% ${100 * (index + 1) / colors.length}%`);
        mark.style.backgroundImage = `linear-gradient(to bottom, ${stops.join(", ")})`;
      }
      mark.classList.toggle("note-anchor", active.some(({ record }) => record.kind === "note"));
      for (const { record } of active) {
        if (!anchorNodes.has(record.annotationId)) anchorNodes.set(record.annotationId, mark);
      }
      container.append(mark);
    }
  }

  let offset = 0;
  for (const span of passage.spans) {
    appendSegment(body, offset, span.start);
    const source = element("span");
    source.dataset.spanId = span.spanId;
    appendSegment(source, span.start, span.end);
    body.append(source);
    sourceSpans.push(source);
    offset = span.end;
  }
  appendSegment(body, offset, passage.text.length);
}

function renderAnnotations(view) {
  const attached = records.filter((record) => record.passageId === view.passage.citation.passageId);
  const state = JSON.stringify(attached);
  if (view.annotationState === state) return;
  view.annotationState = state;
  const anchors = attached.map((record) => ({ record, range: annotationRange(record, view.passage) }));
  renderTranscript(view, anchors.filter(({ range }) => range));
  view.annotationList.replaceChildren(...anchors.map(({ record, range }) => {
    const item = element("li");
    const content = record.kind === "note" ? record.body : "Highlight";
    item.append(element("p", content));
    const controls = element("div", undefined, "passage-actions");
    if (range) controls.append(action("Edit", () => openEditor(view, range, record)));
    const remove = action("Delete", () => deleteAnnotation(view, record, remove));
    controls.append(remove);
    item.append(controls);
    return item;
  }));
  view.annotationList.hidden = !anchors.length;
}

function updateRecords(nextRecords) {
  records = nextRecords;
  passageViews.forEach(renderAnnotations);
  renderSavedAnnotations();
}

function renderSavedAnnotations() {
  savedList.replaceChildren(...records.map((record) => {
    const item = element("li");
    const label = record.kind === "note" ? record.body : record.anchor.quote ?? "Highlight";
    const link = element("a", label);
    link.href = passageLink(record.passageId, record.annotationId);
    link.addEventListener("click", (event) => {
      if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      if (location.href !== link.href) history.pushState(null, "", link.href);
      openLocation();
    });
    item.append(element("p", record.kind === "note" ? "Note" : "Highlight", "citation"), link);
    return item;
  }));
  savedStatus.textContent = records.length ? "" : "No saved annotations.";
}

savedAnnotations.addEventListener("toggle", async () => {
  if (!savedAnnotations.open) return;
  savedStatus.textContent = "Loading saved annotations…";
  try {
    await loadAnnotations();
  } catch {
    savedStatus.textContent = "Saved annotations could not be loaded. Reopen the list to retry.";
  }
});

async function loadAnnotations() {
  const request = ++annotationRequest;
  const next = await readApi("/api/v1/annotations");
  if (request === annotationRequest) updateRecords(next);
  return next;
}

async function deleteAnnotation(view, record, control) {
  control.disabled = true;
  try {
    await readApi(annotationPath(record.annotationId), "DELETE");
    annotationRequest++;
    updateRecords(records.filter((item) => item.annotationId !== record.annotationId));
    view.annotationStatus.textContent = "Annotation deleted.";
  } catch (error) {
    view.annotationStatus.textContent = error instanceof ApiError
      ? error.message
      : "Could not confirm deletion. Reopen the passage to check.";
    control.disabled = false;
  }
}

async function verifyUnknownSave(pending) {
  refreshAfterSave.hidden = true;
  try {
    const latest = await loadAnnotations();
    if (draft !== pending) return;
    const matching = latest.some((record) => !pending.existingIds.has(record.annotationId)
      && record.passageId === pending.payload.passageId && record.kind === pending.payload.kind
      && record.body === pending.payload.body && record.color === pending.payload.color
      && record.anchor.type === "range" && record.anchor.start === pending.anchor.start
      && record.anchor.end === pending.anchor.end && record.anchor.quote === pending.anchor.quote);
    annotationStatus.textContent = matching
      ? "A matching annotation is saved. Close this editor to view it."
      : "Save could not be confirmed. Saved annotations were refreshed. Review the list before retrying.";
    saveAnnotation.disabled = matching;
  } catch {
    if (draft !== pending) return;
    annotationStatus.textContent = "Save could not be confirmed. Refresh saved annotations before retrying.";
    refreshAfterSave.hidden = false;
  }
}

refreshAfterSave.addEventListener("click", () => { if (draft) void verifyUnknownSave(draft); });

annotationForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (!draft || saveAnnotation.disabled) return;
  const pending = draft;
  const kind = annotationKind.value;
  const content = kind === "note" ? { body: annotationNote.value } : { color: annotationColor.value };
  const annotation = pending.annotation;
  pending.payload = {
    passageId: pending.view.passage.citation.passageId,
    anchor: pending.anchor,
    kind,
    body: content.body ?? null,
    color: content.color ?? null,
  };
  pending.existingIds = new Set(records.map((record) => record.annotationId));
  saveAnnotation.disabled = true;
  annotationStatus.textContent = "Saving…";
  try {
    const saved = annotation
      ? await readApi(annotationPath(annotation.annotationId), "PATCH", content)
      : await readApi("/api/v1/annotations", "POST", pending.payload);
    annotationRequest++;
    updateRecords(annotation
      ? records.map((record) => record.annotationId === saved.annotationId ? saved : record)
      : [...records, saved]);
    if (draft !== pending) return;
    editor.close();
    pending.view.annotationStatus.textContent = "Annotation saved.";
  } catch (error) {
    if (draft !== pending) {
      if (!annotation && !(error instanceof ApiError)) void loadAnnotations().catch(() => {});
      return;
    }
    if (!annotation && !(error instanceof ApiError)) {
      await verifyUnknownSave(pending);
    } else {
      annotationStatus.textContent = error instanceof ApiError
        ? error.message
        : "Could not confirm the edit. Your draft was kept.";
      saveAnnotation.disabled = false;
    }
  }
});

function captureForEditor(view) {
  try {
    const anchor = captureSelection(view.body, view.passage.text);
    view.annotationStatus.textContent = "";
    openEditor(view, anchor);
  } catch (error) {
    view.annotationStatus.textContent = error.message;
  }
}

function action(label, handler) {
  const button = element("button", label);
  button.type = "button";
  button.addEventListener("click", handler);
  return button;
}

async function copyText(text, message, status) {
  try {
    await navigator.clipboard.writeText(text);
    status.textContent = message;
  } catch {
    status.textContent = "Clipboard unavailable. Select the text and copy it manually.";
  }
}

function spanControls(sourceSpans, status) {
  const details = element("details", undefined, "span-controls");
  const label = element("label", "Span ");
  const select = element("select");
  sourceSpans.forEach((span, index) => {
    const option = element("option", String(index + 1));
    option.value = String(index);
    select.append(option);
  });
  label.append(select);
  const selectedSpan = () => sourceSpans[Number(select.value)];
  const controls = element("div", undefined, "passage-actions");
  controls.append(
    label,
    action("Select span", () => {
      const selection = window.getSelection();
      const range = document.createRange();
      range.selectNodeContents(selectedSpan());
      selection.removeAllRanges();
      selection.addRange(range);
    }),
    action("Copy span", () => copyText(selectedSpan().textContent, "Span copied.", status)),
  );
  details.append(element("summary", "Source spans"), controls);
  return details;
}

function historicalComparison(view) {
  const { passage } = view;
  const section = element("section", undefined, "version-comparison");
  const information = element("p", "Original passage version.", "citation");
  const comparison = element("div");
  const status = element("p", "", "annotation-status");
  status.setAttribute("role", "status");
  status.textContent = passage.currentPassageId === null ? "This passage has no current version." : "";
  const compare = action("Compare with current passage", async () => {
    compare.disabled = true;
    status.textContent = "Loading current passage…";
    try {
      const original = await readApi(`/api/v1/passages/${encodeURIComponent(passage.citation.passageId)}`);
      if (original.currentPassageId === null) {
        comparison.replaceChildren();
        status.textContent = "This passage has no current version.";
        return;
      }
      const current = await readApi(`/api/v1/passages/${encodeURIComponent(original.currentPassageId)}`);
      if (current.currentPassageId !== original.currentPassageId) {
        comparison.replaceChildren();
        status.textContent = "The current passage changed. Try comparison again.";
        return;
      }
      const heading = element("h4", `Current version · Passage ${current.citation.passageNumber}`);
      comparison.replaceChildren(heading, element("p", current.text, "comparison-text"));
      status.textContent = "";
    } catch {
      comparison.replaceChildren();
      status.textContent = "The current version could not be loaded. The original remains available.";
    } finally {
      compare.disabled = false;
    }
  });
  compare.hidden = passage.currentPassageId === null;
  section.append(information, compare, status, comparison);
  return section;
}

function focusAnnotation(id) {
  const target = passageViews.map((view) => view.anchorNodes.get(id)).find(Boolean);
  if (target) {
    target.tabIndex = -1;
    target.focus();
    target.scrollIntoView({ block: "nearest" });
  } else {
    readerStatus.textContent = "The saved anchor is unavailable in this passage.";
  }
}

function renderPassage(passage, activePassageId) {
  const article = element("article", undefined, "passage");
  const active = passage.citation.passageId === activePassageId;
  article.dataset.passageId = passage.citation.passageId;
  article.dataset.active = active;
  article.tabIndex = -1;
  const header = element("header", undefined, "passage-header");
  const heading = element("h3", `Passage ${passage.citation.passageNumber}`);
  article.setAttribute("aria-label", heading.textContent);
  const link = element("a", "Passage link");
  link.href = passageLink(passage.citation.passageId);
  link.setAttribute("aria-label", `Link to passage ${passage.citation.passageNumber}`);
  const status = element("p", "", "copy-status");
  status.setAttribute("role", "status");
  const actions = element("div", undefined, "passage-actions");
  actions.append(link, action("Copy passage", () => copyText(passage.text, "Passage copied.", status)));
  header.append(heading, actions);
  const body = element("p", undefined, "passage-text");
  const annotationStatus = element("p", "", "annotation-status");
  annotationStatus.setAttribute("role", "status");
  const view = {
    article, body, passage, annotationStatus,
    sourceSpans: [],
    anchorNodes: new Map(),
    annotationList: element("ul", undefined, "passage-annotations"),
  };
  renderAnnotations(view);
  article.append(header, body);
  if (view.sourceSpans.length) article.append(spanControls(view.sourceSpans, status));
  article.append(status, annotationStatus, view.annotationList);
  const annotate = action("Annotate selection", () => captureForEditor(view));
  annotate.addEventListener("pointerdown", (event) => event.preventDefault());
  const historical = Object.hasOwn(passage, "currentPassageId")
    && passage.currentPassageId !== passage.citation.passageId;
  if (historical) article.append(historicalComparison(view));
  else actions.append(annotate);
  return view;
}

async function readPassages(load, activePassageId, focusPassage, annotationId) {
  const request = ++readerRequest;
  if (editor.open) editor.close();
  passageViews = [];
  reader.hidden = false;
  readerHeading.textContent = "Sermon reader";
  readerDate.hidden = true;
  passageList.replaceChildren();
  readerStatus.textContent = "Loading passage…";
  if (focusPassage) readerHeading.focus();
  try {
    const { title, dateCode, passages } = await load();
    if (request !== readerRequest) return;
    readerHeading.textContent = title;
    readerDate.textContent = dateCode;
    readerDate.hidden = false;
    readerStatus.textContent = passages.length ? "" : "This sermon has no passages.";
    passageViews = passages.map((passage) => renderPassage(passage, activePassageId));
    const articles = passageViews.map((view) => view.article);
    passageList.replaceChildren(...articles);
    void loadAnnotations().then(() => {
      if (request === readerRequest && annotationId) focusAnnotation(annotationId);
    }).catch(() => {
      if (request === readerRequest) passageViews.forEach((view) => {
        view.annotationStatus.textContent = "Saved annotations could not be loaded.";
      });
    });
    if (focusPassage) {
      const active = articles.find((article) => article.dataset.active === "true") ?? readerHeading;
      active.focus({ preventScroll: true });
      active.scrollIntoView({ block: "nearest" });
    }
  } catch (error) {
    if (request !== readerRequest) return;
    if (error instanceof ApiError && error.status === 404) {
      readerStatus.textContent = "Passage not found.";
    } else {
      readerStatus.textContent = error instanceof ApiError
        ? `Could not open the passage. ${error.message}`
        : "Could not reach the reading service. Try opening the passage again.";
    }
  }
}

async function readExactPassage(id) {
  const passage = await readApi(`/api/v1/passages/${encodeURIComponent(id)}`);
  const { title, dateCode } = passage.citation;
  return { title, dateCode, passages: [passage] };
}

function openCitation(citation) {
  const { sermonId, passageId } = citation;
  const link = passageLink(passageId);
  if (location.pathname + location.search !== link) history.pushState(null, "", link);
  return readPassages(async () => {
    const sermon = await readApi(`/api/v1/sermons/${encodeURIComponent(sermonId)}`);
    if (sermon.passages.some((passage) => passage.citation.passageId === passageId)) return sermon;
    return readExactPassage(passageId);
  }, passageId, true);
}

function openLocation() {
  const params = new URLSearchParams(location.search);
  const id = params.get("passage");
  if (id !== null) {
    void readPassages(() => readExactPassage(id), id, false, params.get("annotation"));
  } else {
    readerRequest++;
    const restoreSearchFocus = reader.contains(document.activeElement) || editor.open;
    if (editor.open) editor.close();
    passageViews = [];
    reader.hidden = true;
    readerHeading.textContent = "Sermon reader";
    readerDate.hidden = true;
    passageList.replaceChildren();
    readerStatus.textContent = "";
    if (restoreSearchFocus) queryInput.focus();
  }
}

window.addEventListener("popstate", openLocation);
void initializeAuthentication();
