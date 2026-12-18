---
type: assumption
summary: The weight matrix of the linear softmax model of the simple imbalanced setting starts at zero.
axis: initialization
source: "[[kunstner2024heavytailed]]"
locator: "Theorem 3, Appendix I"
review: draft
---

The parameter matrix $V$ of the linear softmax model of [[Classes of one shared input vector with a linear softmax model]] is initialized at zero, $V = 0$, and the source states its rates for both methods from that start.

```quote
On the simple imbalanced setting, gradient flow and continuous time sign descent initialized at ${\mathbf{W}}=0$ minimize the loss of class $k$, $\ell_{k}(t)=-\log(\sigma({\mathbf{W}}(t){\mathbf{e}}_{k})_{k})$, at the rate
```

## Remarks

- The source states this initialization in the theorem itself rather than in the description of the setting, and its proof sets the two weights of each class to zero at $t = 0$ in the coordinates of Lemma 4, the same condition.
- [[Zero initialization]] states the same condition on every trainable parameter, for the least squares model of [[hastie2022surprises]]; here the source states it for the one matrix of the model, and for that model only.
- The source writes this matrix `${\mathbf{W}}$`; this wiki writes it $V$, as [[Classes of one shared input vector with a linear softmax model]] declares.
