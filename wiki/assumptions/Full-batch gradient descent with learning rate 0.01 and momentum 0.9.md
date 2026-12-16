---
type: assumption
summary: "Training is full-batch gradient descent with learning rate 0.01 and momentum 0.9, run for ten thousand iterations."
axis: algorithm
source: "[[pezeshki2021gradient]]"
locator: "Appendix B.2"
review: draft
---

Training minimizes the loss by full-batch gradient descent with a learning rate of $10^{-2}$ and a momentum of $0.9$, for ten thousand iterations, unless a method states otherwise.

```quote
Unless states otherwise, all the methods are trained with Full batch Gradient Descent with a learning rate of $1e-2$ and a momentum of $0.9$ for $10k$ iterations.
```

## Remarks

- The source states this rule in Appendix B.2 for the two-moon experiments of Figure 7 and applies it to the methods compared there; the initialization distribution is not reported.