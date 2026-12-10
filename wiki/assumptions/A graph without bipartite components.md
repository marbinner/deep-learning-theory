---
type: assumption
summary: "The graph on which the smoothing is applied has no connected component that is bipartite, so that the eigenvalues of its normalized Laplacian stay below two."
axis: data
source: "[[li2018deeper]]"
locator: "Theorem 1"
review: draft
---

The graph of a [[Semi-supervised node classification on a graph]] has no connected component that is bipartite. [[li2018deeper]] states its convergence theorem under this condition, and adds that because a self-loop is added to every node before the graph convolution, the graph that the convolution sees has no bipartite component; the condition is what keeps every eigenvalue of the normalized Laplacian strictly below two, so that repeated smoothing has no eigenvalue of modulus one other than the one that belongs to the component indicators.

```quote
If a graph has no bipartite components, then for any $\mathbf{w}\in\mathbb{R}^{n}$, and $\alpha\in(0,1]$, [...] where $\theta_{1}\in\mathbb{R}^{k},\theta_{2}\in\mathbb{R}^{k}$, i.e., they converge to a linear combination of $\{\mathbf{1}^{(i)}\}_{i=1}^{k}$ and $\{D^{-\frac{1}{2}}\mathbf{1}^{(i)}\}_{i=1}^{k}$ respectively.
```

## Remarks

A connected graph is bipartite exactly when the eigenvalue $2$ occurs in the spectrum of its normalized Laplacian, so the condition rules out that eigenvalue. The source writes the condition for the graph without self-loops and then observes that the self-loop added by the graph convolution removes every bipartite component, so the condition holds for the augmented graph whenever it holds for the original one.