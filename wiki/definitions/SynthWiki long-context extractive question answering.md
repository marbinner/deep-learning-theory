---
type: definition
kind: object
summary: A synthetic long-context extractive question answering benchmark with one gold document among many distractor documents in a context of about 28,000 tokens.
axis: [data, target]
source: "[[tang2026position]]"
locator: "Section 4.1"
review: draft
---

**SynthWiki long-context extractive question answering** is the long-context extractive question answering task built from the SynthWiki benchmark: a query is given with many documents concatenated into a single context, exactly one document contains the answer, and the model must generate the answer. Following the original benchmark, contexts of about 28,000 tokens are built by sampling distractor documents and replacing one with the gold document at a random position.

```quote
We evaluate debiased one-pass attention sorting on the SynthWiki benchmark (Peysakhovich and Lerer, 2023), which contains synthetic long-context extractive QA instances with one gold document among many distractors. Following the original setup, we construct contexts of approximately 28K tokens by sampling distractor documents, replacing one with the gold document at a random position.
```

## Remarks

The task has the same one-gold-document structure as [[Multi-document question answering|multi-document question answering]], but its documents are synthetic distractor and gold documents, not NaturalQuestions passages, and the context is about 28,000 tokens. The source evaluates on 200 examples per seed with three seeds and scores a normalized substring match against the gold answer. The same task is used by [[tang2026position]] to test position-bias correction in attention sorting.
