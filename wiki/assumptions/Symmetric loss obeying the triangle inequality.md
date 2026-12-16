---
type: assumption
summary: The loss on a pair of labels is symmetric in its two arguments and obeys the triangle inequality.
axis: objective
source: "[[mansour2009domain]]"
locator: "Theorem 8"
review: draft
---

The loss function $\ell$ on pairs of labels is symmetric, $\ell(y, y') = \ell(y', y)$, and obeys the triangle inequality, $\ell(y, y'') \le \ell(y, y') + \ell(y', y'')$ for all labels $y, y', y''$.

```quote
Assume that the loss function $L$ is symmetric and obeys the triangle inequality.
```

## Remarks

- The source states this condition at the start of Theorem 8, where its loss `L` is a function on pairs of labels. This note writes it $\ell$, as the wiki does for the loss on one example.
- The condition is on the loss alone; it says nothing about the data, the hypothesis class or the algorithm.
