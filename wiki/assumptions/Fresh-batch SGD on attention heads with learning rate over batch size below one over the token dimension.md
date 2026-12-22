---
type: assumption
summary: Every step uses a new batch of sequences, the learning rate is bounded, and the learning rate divided by the batch size is of smaller order than one over the token dimension.
axis: algorithm
source: "[[sagitova2026specialization]]"
locator: "Section II.2, Eqs. (5) to (7), and Section III"
implies: ["[[Online batches from the data distribution]]"]
review: draft
---

Training is plain [[Stochastic gradient descent (definition)|stochastic gradient descent]] with learning rate $\eta$ and a new batch of $B$ independent sequences at every step. As the token dimension $d$ grows,

$$\eta=O(1),\qquad B\geq 1,\qquad \frac{\eta}{B}=o\!\left(\frac1d\right).$$

```quote
We consider the limit of gradient flow on the population loss, obtained by taking $\gamma N_{b}^{-1}=o(D^{-1})$ together with $N_{b}\geq 1$ and $\gamma=\mathcal{O}(1)$
```

## Remarks

- The source names two cases: batches of order $d$ with a learning rate that tends to zero, and batches of fixed size with a learning rate of smaller order than $1/d$.
- After $t$ steps the time of the limiting flow is $\eta t$, and $Bt$ sequences have been used. So an order-one time costs more than order $d$ sequences.
- The source writes $\eta$ as `γ` and $B$ as `N_b`.
