# English corpus source evaluation

Evidence reviewed on 2026-12-07 for Message Search T1.

## Candidates

| Candidate | Publisher or distributor | English edition and access |
| --- | --- | --- |
| MessageHub | Cloverdale Bibleway operates the service. MessageHub provides its own English transcript and passage enumeration, as confirmed by the project owner. | The English inventory is JSON. The per-dateCode combined KJV endpoint returns numbered transcript blocks with Bible cross-reference data. [MessageHub inventory](https://search.messagehub.info/api/languages/en/sermons), [MessageHub FAQ](https://messagehub.info/faqs.html), [operator identification](https://messagehub.info/privacy/). |
| Voice Of God Recordings (VGR) | Voice Of God Recordings, Inc. publishes and distributes its English transcripts. | The English sermon catalog provides individual PDFs and audio links. The Table is also available for reading and search. The sampled catalog includes a v2 edition of *Experiences* (47-1207). [VGR catalog](https://branham.org/MessageAudio), [VGR apps](https://branham.org/en/apps), [47-1207 catalog entry](https://branham.org/en/messagestream/ENG=47-1207). |

The comparison uses the T0 inventory saved on 2026-12-07 and the five combined KJV responses in `data/messagehub-first-five/sermons/`. The candidate search focused on MessageHub and VGR's direct English distribution. Public mirrors surfaced in the search, including one that credits its sample text to VGR. They were outside the edition and permission comparison. [Mirror's source credit](https://williambranham.com/faith-is-the-substance-47-0412/).

## Coverage and edition comparison

- **MessageHub.** The 2026-12-07 inventory at `data/messagehub-first-five/inventory.json` contains 1,214 English rows with 1,214 distinct dateCodes and zero duplicate dateCodes, including when compared case-insensitively. Of these, 1,204 have a date-style code beginning with two digits and a hyphen. The other ten (`CAB-01` through `CAB-10`) are Church Age Book chapters and are excluded from the provisional sermon count. A date-style code is an inventory classification and can include short material such as *Fellowship*. All five sampled responses had transcript blocks. The remaining 1,199 date-style records were outside the text sample.
- **VGR.** Its year-filtered English catalog reports 1,205 original English sermons. This is the publisher's stated total. A complete identifier export and duplicate count were unavailable for this comparison. The one-count difference from MessageHub's provisional sermon total does not identify a specific missing sermon because the catalogs' inclusion rules and full identifier sets have yet to be reconciled. [VGR catalog and count](https://branham.org/MessageAudio).
- **Overlap.** All five sampled MessageHub dateCodes match VGR English catalog entries by code and title, allowing for capitalization. Both catalog records titled *Experiences* in the MessageHub inventory must be distinguished by code (47-1207 and 47-1221). VGR labels 47-1207 as English v2. Use MessageHub's own block numbers for citations to the MessageHub edition. [47-0412](https://branham.org/en/messagestream/ENG=47-0412), [47-1100X](https://branham.org/en/messagestream/ENG=47-1100X), [47-1102](https://branham.org/en/messagestream/ENG=47-1102), [47-1123](https://branham.org/en/messagestream/ENG=47-1123), [47-1207](https://branham.org/en/messagestream/ENG=47-1207).
- **Transcript sample.** The opening two blocks of 47-0412 follow the same opening and second paragraph as the VGR PDF. MessageHub stores numbered blocks with control separators, straight apostrophes and double hyphens where the PDF uses typeset punctuation and spacing. In 47-1102, the first two blocks also align with the opening and second paragraph in the PDF. The first block differs in wording around the reference to eight Sundays, with MessageHub including an extra demonstrative. MessageHub includes a separate Bible cross-reference object in each sampled response. The VGR comparison used the transcript PDF, which presents the transcript as page text. These were opening-passage comparisons from two early sermons, so later blocks, longer-term edition differences and cross-reference equivalence remain unverified. [VGR 47-0412 PDF](https://s3.amazonaws.com/download.branham.org/pdf/ENG/47-0412%20Faith%20Is%20The%20Substance%20VGR.pdf), [VGR 47-1102 PDF](https://download.branham.org.s3.amazonaws.com/pdf/ENG/47-1102%20The%20Angel%20Of%20God%20VGR.pdf).

The local T0 inventory snapshot has SHA-256 `e2af78d41a80211f6ed4dd8ebb4335ab4f43fdbb754a7fde1f3d13ee772102f7`. To reproduce the provisional count and check duplicate identifiers and book-chapter exclusions, run from the repository root:

```sh
shasum -a 256 data/messagehub-first-five/inventory.json
jq '
  map(select(.languageCode == "en") | .dateCode) as $codes
  | ($codes | unique) as $ids
  | {
      english_rows: ($codes | length),
      unique_date_codes: ($ids | length),
      duplicate_date_codes: ($codes | group_by(.) | map(select(length > 1) | .[0])),
      date_style_ids: ($ids | map(select(test("^[0-9]{2}-"))) | length),
      other_ids: ($ids | map(select(test("^[0-9]{2}-") | not)))
    }
' data/messagehub-first-five/inventory.json
```

## Permission for the two intended uses

| Candidate | Local indexing | Serving excerpts to agents |
| --- | --- | --- |
| MessageHub | **Unresolved.** The FAQ describes in-app search and free access. The privacy policy identifies the operator and addresses personal data. The reviewed material does not address copying the MessageHub transcript into an independent local index. [FAQ](https://messagehub.info/faqs.html), [privacy policy](https://messagehub.info/privacy/). | **Unresolved.** The public combined endpoint and FAQ establish how the service supplies text and Bible links. The reviewed material provided no grant to return transcript excerpts to agents or terms for reusing the bundled KJV and cross-reference material. [FAQ](https://messagehub.info/faqs.html), [privacy policy](https://messagehub.info/privacy/). |
| Voice Of God Recordings | **Written permission required under the sampled PDF's notice.** The notice allows certain home printing and expressly requires written permission to store the work in a retrieval system. The Table's disc policy addresses a separate distribution format and does not supply a grant for indexing the PDFs. [VGR PDF copyright notice](https://s3.amazonaws.com/download.branham.org/pdf/ENG/47-0412%20Faith%20Is%20The%20Substance%20VGR.pdf), [The Table disc policy](https://branham.org/articles/MissionaryPolicy). | **Unresolved for the planned excerpt workflow.** VGR describes free downloads and sharing links. The sampled PDF separately restricts website posting without written permission. The materials reviewed provide no explicit grant for returning excerpts through the planned local service or onward through an agent client. [VGR download and link-sharing guidance](https://branham.org/en/articles/7292020_GettingTheWordOut), [VGR PDF copyright notice](https://s3.amazonaws.com/download.branham.org/pdf/ENG/47-0412%20Faith%20Is%20The%20Substance%20VGR.pdf). |

## T5 handoff

**Source decision for the local proof of concept.** Use MessageHub’s English transcript, dateCodes, and passage enumeration. Reconcile T5 against the 1,204 date-coded entries from the 2026-12-07 snapshot using the checksum and counting rule above. VGR supplied comparison material for T1.

**Written permission.** The project will request written permission from MessageHub later for local storage and indexing and for serving excerpts to agents. The project is proceeding with the proof of concept with the permission request deferred. [MessageHub operator contact](https://messagehub.info/privacy/).

## T5 import verification

Use the saved inventory whose checksum is listed above for the pinned 1,204-sermon comparison. From the repository root, run:

```sh
shasum -a 256 data/messagehub-first-five/inventory.json
cargo run --bin import-messagehub -- data/messagehub-first-five /tmp/messagehub-t5.sqlite > /tmp/messagehub-t5-report.json
```

The local five-sermon sample produced 331 searchable passages, 1,199 missing sermon files, and 10 excluded book chapters. It reported zero duplicates, invalid files, failed writes, and refreshes held for review. Both runs exited with status 1 to report incomplete coverage. Repeating the import against the same database produced an identical report and preserved all sermon, passage, and span IDs and search index rows.
