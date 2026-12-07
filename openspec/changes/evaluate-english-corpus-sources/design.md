# Design

## Context

T0 defines an English inventory and per-dateCode combined KJV JSON snapshots. The checked-in fixtures show the data shape. The evaluation will use a dated T0 inventory and representative sermon responses for source evidence. T5 will use the resulting baseline to report imported sermons, duplicates, and gaps.

## Goals / Non-Goals

**Goals** include a reproducible count, enough edition evidence to explain mismatches, and a source decision traceable to the evidence for both intended uses.

**Non-goals** include importer implementation, canonical passage IDs, and full-corpus text reconciliation.

## Decisions

- Compare MessageHub with plausible English transcript candidates using the same fields in a single report. Record publisher, edition, access method, evidence links and dates, inventory scope, and any coverage or permission limits. Record how alternatives were sought if comparable evidence is unavailable.
- Count unique English sermon identifiers from each available inventory and record the counting rule, snapshot date, duplicate identifiers, exclusions, and known gaps. For MessageHub, use dateCode as the source identifier. For overlapping sermons, compare source IDs, dates and titles, then inspect representative transcript samples for wording, segmentation, and differences such as KJV references. Record uncertain matches explicitly so they do not inflate confirmed overlap.
- Record the expected identifiers for the selected source, or an exact reference to the dated inventory plus the rule for deriving them, so T5 can reproduce the denominator. Distinguish inventory coverage from verified text availability and note the scope of fetch and transcript sampling.
- Assess local indexing and serving excerpts to agents independently against primary evidence. Record relevant conditions and unresolved questions, including whether transcript and bundled content are covered by different terms. Select a source only if the evidence supports both intended uses and a reproducible baseline. Otherwise record the specific T5 blocker and what evidence would resolve it.

## Risks / Trade-offs

- Inventories can change between T1 and T5. Reference the exact snapshot used for counts.
- Edition and metadata differences can make identical sermons appear distinct. Preserve source identifiers and the evidence for ambiguous matches.
- Sampled text can establish examples of edition differences. Record sampling limits so readers can distinguish those observations from corpus-wide findings.
