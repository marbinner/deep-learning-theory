---
type: definition
kind: object
family: benchmark
summary: "A long-context retrieval test that places one fact at a chosen depth of a long context and scores whether a model retrieves it."
source: "[[Needle In A Haystack (Kamradt)]]"
locator: "README"
measures: "Whether a model can retrieve a fact placed at any depth of a long context."
domain: long-context
metric: "Exact match for the single-fact task; fractional score for the multi-fact task."
review: draft
---

**Needle in a haystack** is a long-context retrieval test. A long context, the haystack, is assembled from unrelated text, such as Paul Graham essays; one fact, the needle, is placed at a chosen depth of that context; and a question asks for the needle's value. The test sweeps over context lengths and needle depths, so that each cell is one generated prompt; the single-fact task is scored by exact match, while the multi-fact task is scored fractionally. The repository's original runs applied the test to OpenAI's GPT-4-128K and Anthropic's [[Claude 2.1]], and its current version adds multi-fact, UUID and UUID-chain tasks to the single-fact sweep.

```quote
`niah` runs a sweep of `(context length × needle depth)` cells against any configured model, scores each response, and writes one result row per cell to a JSONL file. [...] `single` One fact placed at one depth; exact-match scored.
```

## Remarks

The repository preserves the result files of its original runs, and the current version of the tool keeps the single-fact task alongside the added multi-fact, UUID and UUID-chain tasks.
