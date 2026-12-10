---
type: assumption
summary: Every example of the prompt has the same fixed length k, and the test input has that length too; the source leaves variable-length examples to future work.
axis: target
source: "[[xie2022explanation]]"
locator: "Section 2, Prompt distribution"
review: draft
---

The length $k$ of every example of the prompt is fixed: the input of each example is a sequence of $k-1$ tokens and its output is one token, and the test input has the same length. The source fixes $k$ for simplicity and leaves extending the analysis to variable $k$ to future work; its Theorem 3 does treat a test input whose length is random.

```quote
The example length $k$ is fixed for simplicity — we leave extending our analysis to variable $k$ as future work..
```

## Remarks

- The source's Theorems 2 and 3 both state their bounds for $k \ge 2$: the example length is the quantity that their bounds improve with.
- The condition is the one part of the setup that the source's simulations vary: the GINC experiments use example lengths $k \in \{3, 5, 8, 10\}$ and compare them.
