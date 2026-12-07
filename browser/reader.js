const form = document.querySelector("#search-form");
const queryInput = document.querySelector("#query");
const results = document.querySelector("#results");
const searchStatus = document.querySelector("#search-status");
const pagination = document.querySelector("#pagination");
const previous = document.querySelector("#previous");
const next = document.querySelector("#next");
const PAGE_SIZE = 10;
const readerHeading = document.querySelector("#reader-heading");
const readerDate = document.querySelector("#reader-date");
const readerStatus = document.querySelector("#reader-status");
const passageList = document.querySelector("#passages");

class ApiError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

async function readApi(path) {
  const response = await fetch(path, { headers: { Accept: "application/json" } });
  if (!response.ok) {
    const payload = await response.json().catch(() => null);
    throw new ApiError(response.status, payload?.error?.message ?? "The server returned an error.");
  }
  return response.json();
}

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

function passageLink(passageId) {
  return `/?${new URLSearchParams({ passage: passageId })}`;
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
  const sourceSpans = [];
  let offset = 0;
  for (const span of passage.spans) {
    body.append(document.createTextNode(passage.text.slice(offset, span.start)));
    const source = element("span", passage.text.slice(span.start, span.end));
    source.dataset.spanId = span.spanId;
    body.append(source);
    sourceSpans.push(source);
    offset = span.end;
  }
  body.append(document.createTextNode(passage.text.slice(offset)));
  article.append(header, body);
  if (sourceSpans.length) article.append(spanControls(sourceSpans, status));
  article.append(status);
  return article;
}

async function readPassages(load, activePassageId, focusPassage) {
  const request = ++readerRequest;
  readerHeading.textContent = "Sermon reader";
  readerDate.hidden = true;
  passageList.replaceChildren();
  readerStatus.textContent = "Loading passage…";
  try {
    const { title, dateCode, passages } = await load();
    if (request !== readerRequest) return;
    readerHeading.textContent = title;
    readerDate.textContent = dateCode;
    readerDate.hidden = false;
    readerStatus.textContent = passages.length ? "" : "This sermon has no passages.";
    const articles = passages.map((passage) => renderPassage(passage, activePassageId));
    passageList.replaceChildren(...articles);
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
  const id = new URLSearchParams(location.search).get("passage");
  if (id !== null) {
    void readPassages(() => readExactPassage(id), id, false);
  } else {
    readerRequest++;
    readerHeading.textContent = "Sermon reader";
    readerDate.hidden = true;
    passageList.replaceChildren();
    readerStatus.textContent = "Open a search result to read the sermon.";
  }
}

window.addEventListener("popstate", openLocation);
openLocation();
