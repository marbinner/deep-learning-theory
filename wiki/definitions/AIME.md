---
type: definition
kind: object
family: benchmark
summary: "A high-difficulty mathematics competition and qualifier for the USAMO, evaluated as an answer-based benchmark of 30 problems scored by pass@1."
source: "[[balunovic2025matharena]]"
locator: "Sections 3.1, 3.2, 3.3 and 4, and Table 1"
measures: "The ability to solve high-difficulty competition mathematics problems."
domain: mathematics
metric: "pass@1: the fraction of responses whose final numerical answer is equivalent to the ground truth."
items: 30
review: draft
---

**AIME** is a high-difficulty mathematics competition and a qualifier for the USAMO. In the benchmark it is an answer-based competition: a model's final answer is extracted from its response and checked for equivalence with the ground truth, each question is answered four times, and the accuracy is the pass@1 score over those responses ([[balunovic2025matharena]], Sections 3.2, 3.3 and 4). The AIME of 2025 that the benchmark evaluates has 30 problems ([[balunovic2025matharena]], Table 1).

```quote
Final-answer competitions are easier to evaluate but tend to be less challenging. For these, we focus on high-difficulty competitions such as AIME (a qualifier for the USAMO) and several more difficult university-organized tournaments.
```

## Remarks

- This entry takes its definition as a benchmark from the evaluation of the 2025 competition in [[balunovic2025matharena]], which reports the benchmark's own four-response pass@1 protocol; the source does not report the rules of the examination or the scoring of the human competition.