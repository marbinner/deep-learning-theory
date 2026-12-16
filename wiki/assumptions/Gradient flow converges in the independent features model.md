---
type: assumption
summary: "The gradient flow of the one-hidden-layer network converges and satisfies the technical conditions of Theorem E.1."
axis: trajectory
source: "[[morwani2023simplicity]]"
locator: "Theorem 4.1 and Appendix E"
review: draft
---

The gradient flow on the cross-entropy loss converges in the infinite-width rich-regime limit and satisfies the technical conditions of Theorem E.1 of the source, a restatement of a convergence theorem of Chizat and Bach.

```quote
if gradient flow for 1-hidden layer FCN under rich initialization in the infinite width limit with cross entropy loss converges and satisfies the technical conditions in Theorem E.1
```

## Remarks

This is an assumption about the run rather than a consequence of the setup: the source does not prove that the gradient flow converges in this setting. Theorem 4.1 is conditional on it.
