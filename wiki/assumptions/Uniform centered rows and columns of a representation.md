---
type: assumption
summary: The rows and columns of the population activation matrix of a representation have uniform norms and are centered.
axis: data
source: "[[chun2025estimating]]"
locator: "Section 3.1, Appendix B"
review: draft
---

Let $\Phi^{(\infty)}$ be the population activation matrix of a representation: its rows are the activation vectors of the stimuli over all neurons, and its columns the responses of all neurons to one stimulus. The condition says that the squared norms of the rows, and of the columns, are the same for every row and every column, and that each column is centered: its mean over the stimuli is zero.

```quote
We find that the naive PR estimate, i.e., the dimensionality of the sample matrix, scales as [...] under the assumptions that the norms of the rows (and also columns) of $\Phi^{(\infty)}$ are uniform and centered, and $P$, $Q$, and $\gamma$ are large (see Sec. B for details).
```

> [!notation]
> - $\Phi^{(\infty)}$ — the population activation matrix: one row per stimulus, one column per neuron, in the limit of infinitely many of both.
> - $\gamma$ — the participation ratio: the squared sum of the eigenvalues over the sum of their squares.
> - $G$ — a constant matrix of large dimensionality in the example generative process.

## Remarks

- The source states the condition for the scaling law of its naive estimator in Section 3.1 and derives the law in Appendix B under it, together with $n$, $p$ and $\gamma$ large; the derivation in Appendix B itself drops the centering (see the paper note). It gives one example generative process that satisfies the condition: the activation $\varphi(x, w) = x^\top G w$ with a constant matrix $G$ of large dimensionality and isotropic inputs and neuron parameters with finite variance.
- The condition is about the population matrix, not about the finite sample: a sample drawn from a matrix that meets it can have rows of very different norms.
- The source centers each column across stimuli in its main estimator, which it calls the task centering; the condition here is on the uncentered matrix plus centering, as Section 3.1 states it.