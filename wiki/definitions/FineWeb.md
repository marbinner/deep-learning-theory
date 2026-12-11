---
type: definition
kind: object
family: dataset
summary: "A 15-trillion token corpus of text from 96 Common Crawl snapshots, filtered and deduplicated for language-model pretraining."
axis: [data, target]
source: "[[penedo2024fineweb]]"
locator: "Section 1"
review: draft
---

**FineWeb** is a corpus of English text for pretraining language models, built from 96 Common Crawl snapshots, filtered by a set of heuristics and deduplicated: 15 trillion tokens when tokenized with the GPT-2 tokenizer ([[penedo2024fineweb]], Section 1). A model trained on it is trained on the next-token prediction task over that text, so the corpus fixes the distribution of the inputs and of the target together.

```quote
In this work, we introduce FineWeb, a 15-trillion token dataset derived from 96 Common Crawl snapshots that produces better-performing LLMs than other open pretraining datasets.
```

## Remarks

- The source also releases FineWeb-Edu, a 1.3-trillion token subset that a classifier rates as educational; this note is the full corpus.
- The corpus is a snapshot of Common Crawl after the source's filtering and deduplication, so its distribution is that of the snapshots and of the filter, not of the web.
- The family properties are left empty because the source states no number of examples, classes or input size in the sense of the catalogue; the size it gives is the number of tokens.