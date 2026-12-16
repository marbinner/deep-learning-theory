---
type: assumption
summary: "Each response has a fixed maximum length in tokens, and truncated responses that do not reach an accepted final answer are scored as incorrect."
axis: algorithm
source: "[[yang2026when]]"
locator: "Section 3.1"
review: draft
---

Each response is generated up to a fixed maximum number of tokens per response. A response that reaches the limit is truncated, and a truncated completion that does not reach an accepted final answer is scored as incorrect.

```quote
base models and RLVR models truncate at the per-response token limit at sharply different rates, and truncated completions that fail to reach a boxed answer are scored as incorrect. [...] Consequently, the token limit is an integral part of the pass@$k$ estimand.
```

## Remarks

- The source reports that base models truncate more often than RLVR checkpoints at an 8k-token limit, and that the limit can create, mask or reverse a crossover (Section 1 and Section 3.1).
