---
type: assumption
axis: objective
summary: The objective is total squared reconstruction error plus an l1 penalty of strength at most 1/sqrt(m) on the hidden activations.
source: "[[lecomte2023causes]]"
locator: "Sections 2.1 and 2.3"
review: draft
---

For the [[Shallow tied-weight autoencoder with ReLU output and no biases|shallow tied-weight autoencoder]] with rows $A_i$ of $A$, the training objective is the total squared reconstruction error on the $N$ basis-vector inputs plus an $\ell_1$ penalty of strength $\lambda$ on the hidden activations:

$$\mathcal{L} = \sum_{i=1}^{N} \left( \left(1 - \lVert A_i \rVert^2\right)^2 + \sum_{j \ne i} \varphi(A_i \cdot A_j)^2 + \lambda \lVert A_i \rVert_1 \right),$$

with $\lambda \le 1/\sqrt{m}$ so that the penalty does not kill all weights immediately.

```quote
Let us consider total squared error loss $\mathcal{L}$, which can be written as
$$\sum_{i}\left(\left(1-\mathopen{}\left\lVert W_{i}\vphantom{f}\right\rVert^{2}\right)^{2}+\sum_{j\neq i}\text{ReLU}(W_{i}\cdot W_{j})^{2}+\lambda\mathopen{}\left\lVert W_{i}\vphantom{f}\right\rVert_{1}\right).$$
[...]
$\lambda\leq 1/\sqrt{m}$ so that the $l_{1}$ regularization doesn’t kill all weights immediately.
```

## Remarks

The source writes `W` for the weight matrix and `W_i` for its $i$-th row, which this note writes $A$ and $A_i$. The sum is over the $N$ basis-vector inputs, and the regularizer is the $\ell_1$ norm of each hidden activation.
