# Updated skill live run

## Session and method

I followed the updated `skills/message-search/SKILL.md` and its API reference in a live Codex agent session on 2026-12-08. The service used the same database as the baseline: `/tmp/message-search-eval.sqlite`, SHA-256 `6c701f543b93ea789014245ae6a1557d090a1a227d1a0cc2c1c266d0280e9561`, five sermons and 331 current passages, at `http://127.0.0.1:8988`. The unchanged 16 prompts and expected passage IDs are in [`sermon-questions.json`](../evaluation/sermon-questions.json).

For each question, I searched with `includeText=true`, then fetched each expected passage by ID. All 20 expected passage texts returned by ranked search matched direct passage lookup exactly. The exact and approximate quote checks matched canonical text, and the citations used the expected IDs.

## Retrieval results

| Question | Live calls and result |
| --- | --- |
| Q01 | Plain phrase `"faith is the substance of things hoped for"` found 47-0412 §13 at rank 5. Verified wording: “faith is the substance of things hoped for, the evidence of things not seen.” |
| Q02 | Plain phrase `"stand before your prayer"` found 47-1123 §19 at rank 1. The passage says “nothing shall stand before your prayer if you'll be sincere and get the people to believe you.” The condition is part of the quote. |
| Q03 | Vocabulary lookup for `Savior` returned count 0 and suggestion `saviour` (distance 1, 8 passages). Searching `saviour` found 47-0412 §68 at rank 1. |
| Q04 | Boolean query `people AND love AND Jesus` found 47-1123 §21 at rank 3. It says people outside would know they “really love Jesus” when churches go together as one. |
| Q05 | Boolean query `Jesus AND heal AND (all OR sick)` found 47-1123 §7 at rank 2. The passage says Christ did not heal all who came and healed those he was led to heal. |
| Q06 | Boolean query `healed AND (serve OR trust OR sin)` found 47-1123 §11 at rank 1. The text says to believe, serve, and trust God, and warns that the condition may return otherwise. |
| Q07 | Separate searches found 47-0412 §59 and 47-1123 §11 at rank 1 each. The answer kept “according to your faith” separate from the other sermon’s direction to believe, serve, and trust God. |
| Q08 | Boolean query `(church OR churches) AND (together OR union OR agree OR "one heart")` found 47-1207 §3 at rank 1 and 47-1123 §21 at rank 5. Both sermons were read before describing their related but distinct examples of cooperation. |
| Q09 | Vocabulary lookup for `Canadain` returned count 0, including `canadian` (distance 1) and `canadians` (distance 2). Search `Canadians AND Americans` found 47-1123 §18 at rank 1. |
| Q10 | Initial query `healing AND Christian AND faith` missed because the passage uses `heal`, not `healing`. Refined query `heal AND Christian` found 47-1123 §13 at rank 1. |
| Q11 | `percent AND healed` found 47-1123 §17 at rank 1. The answer reported 70% as the speaker’s lowest meeting count, 98% at Winnipeg, and a later Vancouver estimate based on incoming testimonies. It did not claim that all cases were confirmed well long term. |
| Q12 | Initial `doctor AND statements AND healing` missed. Refined query `doctor AND definite` found 47-1123 §42 at rank 1. The passage mentions doctors’ statements but names none, so the answer said no names could be verified. |
| Q13 | `heal AND show` found 47-1123 §7 at rank 1; `healing AND miracle AND perform` found §67 at rank 1. The answer separated the statement about Jesus from the speaker’s claim that he prayed and was permitted to heal by God’s power. |
| Q14 | `faith AND substance AND evidence` found 47-0412 §§13 and 49 at ranks 6 and 9. `Bible AND knife AND faith` found §49 at rank 1. The definition and knife illustration were quoted from their respective passages. |
| Q15 | `gift AND healing AND miracle` found 47-1123 §67 at rank 3; `Saviour AND Peter` found 47-0412 §68 at rank 1. The text directly attributes the healing gift to God and says the preacher was permitted to act; describing him as a channel for that gift is an interpretation. |
| Q16 | `Phoenix AND (healed OR healing) AND months` found no supporting passage. Related passage 47-1123 §17 was checked and concerns Winnipeg and Vancouver, not a six-month Phoenix count. The answer left that count unverified. |

## Assessment

The recorded plain-search baseline retrieved every expected passage for 11 of the 15 answerable questions. Four questions needed expansion or a better query: Q03 and Q09 used spelling suggestions; Q13 and Q15 needed related terms across their expected passages. In the live run, Q10 and Q12 also exposed brittle initial word choices, then succeeded after trying the transcript’s indexed forms. After refinement, the skill found all expected passages for Q01–Q15. Q16 remained unsupported and was correctly left unanswered. This was query planning and word-form handling; no relevant passage appeared in results and then went unnoticed.

The set includes several low-overlap paraphrases and three cross-sermon questions. Successful Boolean and alternate-form queries found their expected passages within the first ten results, so this sample gives no retrieval evidence for changing ranking or adding semantic search. The skill now tells agents to test alternate transcript wording and inflected forms. This five-sermon sample does not estimate performance on the full corpus.

## Claude Code portability check

The Claude Code CLI is not installed (`claude` is not on PATH), and no Claude app was found in `/Applications`, so a live Claude Code invocation could not be run here. The package structure check passed: the download puts `SKILL.md` directly under `message-search/`, and [`INSTALL.md`](../skills/message-search/INSTALL.md) directs users to `.claude/skills/message-search/` and `/message-search`, consistent with the [Claude Code skills documentation](https://code.claude.com/docs/en/skills). A real Claude Code discovery check remains unverified until that host is installed.
