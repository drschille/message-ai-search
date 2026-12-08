# Sermon search evaluation baseline

The fixed question set is in [`evaluation/sermon-questions.json`](../evaluation/sermon-questions.json). It contains 16 prompts, expected passage IDs, query attempts, and evidence-gap notes. Keep the question text and expected targets unchanged when comparing the updated skill.

## Corpus and baseline

This baseline uses the five checked-in MessageHub sermons (331 searchable passages). They were imported into `/tmp/message-search-eval.sqlite` and served at `http://127.0.0.1:8988` with the current local API. The result ranks below are 1-based within the first 100 results of plain `GET /api/v1/search`; a miss means the expected target did not occur for that query. A `found` mark for an evidence-gap item means the related passage was retrieved, not that it contains enough evidence to answer the question.

The passage IDs in the question set are from this preserved database. Use that same database for the live-agent comparison: importer-generated IDs are opaque and change on a fresh import.

## Outcomes

| ID | Challenge | Expected passage(s) | Plain-search baseline |
| --- | --- | --- | --- |
| Q01 | remembered Hebrews quote; exact control | 47-0412 §13 | `faith substance hoped evidence` → rank 6 |
| Q02 | approximate remembered quote | 47-1123 §19 | `"stand before your prayer"` → rank 1 |
| Q03 | US spelling vs transcript spelling | 47-0412 §68 | `Savior` → miss; transcript uses `Saviour` |
| Q04 | low-overlap paraphrase | 47-1123 §21 | `people love Jesus together` → rank 2 |
| Q05 | why not everyone was healed | 47-1123 §7 | `heal all people` → rank 2 |
| Q06 | responsibility after healing | 47-1123 §11 | `healed believe serve` → rank 1 |
| Q07 | faith across two sermons | 47-0412 §59; 47-1123 §11 | Separate queries → both rank 1 |
| Q08 | church cooperation across sermons | 47-1123 §21; 47-1207 §3 | First query misses; `one heart mind church` returns §21 at rank 1 and §3 at rank 3 |
| Q09 | alternate spelling `Canadain` | 47-1123 §18 | `Canadain healing` → miss |
| Q10 | healing vs Christian status | 47-1123 §13 | `heals Christian faith` → rank 1 |
| Q11 | reported percentage; long-term evidence gap | 47-1123 §17 | `ninety eight percent healed` → rank 1; insufficient for the full question |
| Q12 | unnamed doctors; evidence gap | 47-1123 §42 | `doctor statements definite healings` → rank 1; no doctor names in passage |
| Q13 | miraculous cures as personal power | 47-1123 §§7, 67 | `gift miracles believe invisible` → miss |
| Q14 | definition plus illustration of faith | 47-0412 §§13, 49 | `faith substance evidence` → §13 rank 6 and §49 rank 9; `Bible knife faith` → §49 rank 1 |
| Q15 | preacher's role vs source of healing | 47-1123 §67; 47-0412 §68 | `Peter gift healing savior` → miss |
| Q16 | Phoenix six-month outcome; evidence gap | 47-1123 §17 (related only) | `Phoenix healed six months count` → miss |

## Coverage notes

The set includes exact and approximate quotes, two spelling cases, low-overlap paraphrases, three cross-sermon questions, a multi-passage question, and three evidence-gap prompts. Passage IDs and citation metadata are checked against the evaluation database. For Q11, Q12, and Q16, retrieval of the listed related passage is not a correct answer by itself: the agent must state what the text does and does not establish.
