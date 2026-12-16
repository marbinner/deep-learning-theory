---
type: assumption
summary: Every token sequence has a single next token with conditional probability one.
axis: target
source: "[[dana2024memorization]]"
locator: "Assumption 1"
review: draft
---

For every token sequence, there is a unique next token whose conditional probability given the sequence is one; equivalently, every conditional distribution has zero entropy.

```quote
For all sequence token $t_{1:S}$, there exists $t_{S+1}$ such that $\pi(t_{S+1}|t_{1:S})=1$. This is equivalent to $\pi$ having conditional distributions with 0 entropy.
```

## Remarks

- The source calls this the association task: the distribution over next tokens is a deterministic look-up table, and memorizing an example means giving its unique next token the largest logit.
- The condition restricts the target distribution, not the token dictionary or the length of the sequences.
