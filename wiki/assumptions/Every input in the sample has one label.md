---
type: assumption
summary: "Each input in the dataset is associated with a single label, so the conditional label distribution on the sample is degenerate."
axis: [data, target]
source: "[[nielsen2025closeness]]"
locator: "Section 3, Corollary 3.2"
review: draft
---

In the dataset under consideration, every input $x$ is associated with exactly one label $y$. There are no two examples with the same input and different labels, so the empirical conditional distribution of the label given an input is supported on a single label.

```quote
Assume we have a data distribution where only one label is associated with each unique input.
```

## Remarks

- This is the condition under which the negative log-likelihood of a correctly classified example can be driven to zero in the construction of [[nielsen2025closeness]]'s Corollary 3.2.
- It allows different inputs to carry the same label; only repeated appearances of one input with conflicting labels are excluded.
