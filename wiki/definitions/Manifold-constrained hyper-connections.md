---
type: definition
kind: object
family: connection
summary: "Hyper-connections whose residual mixing matrix is projected onto the doubly stochastic matrices, so that each stream is a convex combination of the streams before it."
axis: architecture
source: "[[xie2025mhc]]"
locator: "Sections 4.1 and 4.2"
variant-of: "[[Hyper-connections]]"
topology: hyper-connection
streams: 4
mixing: input-dependent
constraint: "The residual mapping is doubly stochastic: its entries are non-negative and each row and column sums to one, which a Sinkhorn-Knopp projection enforces; the input mapping lies in $(0, 1)$ and the output mapping in $(0, 2)$, as a logistic function and twice a logistic function of the unconstrained coefficients."
review: draft
---

**Manifold-constrained hyper-connections (mHC)** are [[Hyper-connections|hyper-connections]] in which the matrix that mixes the residual streams is constrained to be doubly stochastic. The residual state before layer $l$ is an $r \times m$ matrix $E_l$ whose $r$ rows are the streams, and layer $l$ updates it by

$$E_{l+1} = G_l E_l + V_l\, u_l,$$

where $A_l$ is the $1 \times r$ input mapping, $A_l E_l$ is the $m$-dimensional input of layer $l$ and $u_l$ its output, $G_l$ is the $r \times r$ residual mapping and $V_l$ is the $r \times 1$ output mapping. In mHC, $G_l$ is the projection of an unconstrained matrix $\tilde{G}_l$ onto the Birkhoff polytope, the set of non-negative $r \times r$ matrices whose rows and columns each sum to one, so that $G_l E_l$ is a convex combination of the streams and $\lVert G_l \rVert \le 1$. The projection is the Sinkhorn-Knopp one: it exponentiates $\tilde{G}_l$ and then alternates column and row normalization for a fixed number of steps; the input mapping is passed through a logistic function, so it lies in $(0, 1)$, and the output mapping through twice a logistic function, so it lies in $(0, 2)$.

```quote
While the original identity mapping ensures stability by enforcing $\mathcal{H}^{\mathrm{res}}_{l}=\mathbf{I}$, it fundamentally precludes information exchange within the residual stream, which is critical for maximizing the potential of multi-stream architectures. Therefore, we propose projecting the residual mapping onto a manifold that simultaneously maintains the stability of signal propagation across layers and facilitates mutual interaction among residual streams to preserve the model’s expressivity.
To this end, we restrict $\mathcal{H}^{\mathrm{res}}_{l}$ to be a doubly stochastic matrix, which has non-negative entries where both the rows and columns sum to 1. Formally, let $\mathcal{M}^{\mathrm{res}}$ denote the manifold of doubly stochastic matrices (also known as the Birkhoff polytope).
```

> [!notation]
> - $r$ — the number of residual streams: the expansion rate of the residual stream.
> - $E_l$ — the residual state before layer $l$: an $r \times m$ matrix whose rows are the streams.
> - $A_l$ — the input mapping of layer $l$: the $1 \times r$ row vector that forms the layer input $A_l E_l$.
> - $u_l$ — the output of layer $l$ on that input: a row vector in $\mathbb{R}^m$.
> - $G_l$ — the residual mapping of layer $l$: the $r \times r$ matrix that mixes the streams.
> - $\tilde{G}_l$ — the unconstrained matrix that the projection turns into $G_l$.
> - $V_l$ — the output mapping of layer $l$: the $r \times 1$ column vector that writes the layer output back into the streams.

## Remarks

- The constraint is what separates mHC from [[Hyper-connections]]: a hyper-connection leaves $G_l$ free, and the product of the residual mappings over many layers can then amplify or attenuate the signal ([[xie2025mhc]], Sections 3.1 and 4.1).
- The set of doubly stochastic matrices is closed under multiplication, so a composite residual mapping over any number of layers is doubly stochastic as well ([[xie2025mhc]], Section 4.1).
- The source stops the Sinkhorn-Knopp iteration after twenty steps, so the residual mapping is only approximately doubly stochastic, and it reports that the composite mapping then reaches a maximum gain of about 1.6, against about 3000 for hyper-connections ([[xie2025mhc]], Sections 4.2 and 5.4).
- When $r = 1$ the doubly stochastic condition becomes the scalar one, so the residual mapping is the identity, $G_l = 1$, which the source calls recovering the original identity mapping; the input and output mappings $A_l$ and $V_l$ are still the constrained scalars of the construction, a logistic function of one and twice a logistic function of the other ([[xie2025mhc]], Sections 4.1 and 4.2).
- The source writes the residual state as `x_l`, the input, residual and output mappings as `H^pre_l`, `H^res_l` and `H^post_l`, the layer function as `F`, and the expansion rate as `n`; this note writes $E_l$, $A_l$, $G_l$, $V_l$, $u_l$ and $r$, because $n$ is the number of training examples and $B$ the batch size in this wiki.
- The source uses an expansion rate of 4 in all of its models and reports that the typical rate is much smaller than the width; the property `streams` records that value ([[xie2025mhc]], Sections 3 and 5.1).
