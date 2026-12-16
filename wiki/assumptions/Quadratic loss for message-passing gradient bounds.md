---
type: assumption
axis: objective
summary: "The loss whose gradient is bounded for a deep message-passing network is a quadratic loss."
source: "[[digiovanni2023oversquashing]]"
locator: "Theorem 4.2"
review: draft
---

The training objective $\mathcal{L}$ of the message-passing network in the vanishing-gradient theorem is a quadratic loss.

```quote
Consider an $\mathsf{MPNN}$ as in Eq. (2) for $m$ layers with a quadratic loss $\mathcal{L}$.
```

## Remarks

The source writes out the quadratic loss in Appendix C.1 as one half of the sum over nodes of the squared distance between the final-layer node feature and its ground-truth value; the bound of Theorem 4.2 uses that this loss is quadratic in the final-layer node features, not in the parameters.
