---
type: result
summary: A single-head linear self-attention layer can be given weights whose update on each token is exactly the change of the labels induced by one step of gradient descent on the squared error of a linear model fitted to the tokens.
rigor: proved
kind: proposition
provenance: published
source: "[[vonoswald2023transformers]]"
locator: "Proposition 1 and Appendix A.1"
review: draft
---

Let a 1-head linear self-attention layer act on the tokens $e_j = (x_j, y_j)$, for $j = 1, \dots, n$, and let $A$ be the weight matrix of a linear model $y = A x$ that is to be fitted to them. Then there are key, query and value matrices and a projection matrix such that one layer update is

$$e_j \leftarrow \left(x_j,\; y_j + \frac{\eta}{n}\sum_{i=1}^{n}\left(A x_i - y_i\right) x_i^\top x_j\right) = \left(x_j,\; y_j - (A' - A) x_j\right),$$

for every token $j$, where

$$A' = A - \frac{\eta}{n}\sum_{i=1}^{n}\left(A x_i - y_i\right) x_i^\top$$

is the weight matrix after one step of gradient descent with learning rate $\eta$ on

$$\frac{1}{2n}\sum_{i=1}^{n}\left\lVert A x_i - y_i\right\rVert^2 .$$

For a query token whose $y$-entry is initialized to $-A x_{\text{query}}$, negating the updated $y$-entry gives the prediction of the updated linear model. In the experiments of [[vonoswald2023transformers]] the query token is set so that the initial prediction is zero.

```quote
Given a 1-head linear attention layer and the tokens $e_{j}=(x_{j},y_{j})$, for $j=1,\ldots,N$, one can construct key, query and value matrices $W_{K},W_{Q},W_{V}$ as well as the projection matrix $P$ such that a Transformer step on every token $e_{j}$ is identical to the gradient-induced dynamics $e_{j}\leftarrow(x_{j},y_{j})+(0,-\Delta Wx_{j})=(x_{i},y_{i})+P\,VK^{T}q_{j}$ such that $e_{j}=(x_{j},y_{j}-\Delta y_{j})$. For the test data token $(x_{N+1},y_{N+1})$ the dynamics are identical.
```

> [!notation]
> - $e_j$ — token $j$ of the sequence that the attention layer acts on: the pair of an input and its label.
> - $A$ — the weight matrix of the linear model that the in-context examples are fitted with.

## Proof

By construction, in [[vonoswald2023transformers]], Proposition 1 and Appendix A.1. The key and query matrices select the input part of each token, so that the attention weight between tokens $j$ and $i$ is $x_i^\top x_j$; the value matrix carries the residual of the in-context examples under the initial weight, $W_0 x_i - y_i$ in the source's notation, which is $A x_i - y_i$; the projection scales by $\eta/n$.

## Remarks

- The construction is not unique. Only the product of the projection with the value matrix and the product of the key with the query matrix are fixed, and rescaling the two products by reciprocal factors, one multiplied by a scalar and the other divided by the same scalar, leaves the update unchanged (Section 2, after Proposition 1).
- The source writes `W` for the matrix that this note calls $A$, and `W_0` for its value at initialization.
- The same construction can be stacked: each further layer performs another gradient step.
