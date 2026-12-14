---
type: result
summary: For any embedding matrix, the capacities of all features sum to at most the number of embedding dimensions.
rigor: proved
kind: theorem
provenance: published
source: "[[scherlis2022polysemanticity]]"
locator: "Appendix F"
uses: ["[[Feature capacity]]"]
about: ["[[Superposition]]"]
review: draft
---

For any embedding matrix $E \in \mathbb{R}^{m \times N}$ and the [[Feature capacity|capacities]] $C_i$ it defines,

$$\sum_{i=1}^{N} C_i \le m.$$

An embedding matrix that saturates the bound is called *efficient* in the source.

```quote
Suppose we have $N$ features and $D$ neurons, with $N\geq D$.
[...]
Let our embedding matrix be $W_{ai}$, with shape $[D,N]$. The embedding vectors in $\mathbb{R}^{D}$ are column vectors $\vec{w}_{i}:=W_{:,i}$ with components $[w_{i}]_{a}=W_{ai}$.
[...]
Our aim is to show that

$$\sum_{i=1}^{N}C_{i}\leq D$$

and to determine the conditions under which equality holds.
```

## Proof

In the source, Appendix F. The capacities are the squared diagonal entries of an inner-product matrix whose rows are unit vectors. Cauchy–Schwarz bounds each entry by the squared norm of a column of an orthonormal basis matrix for the row space, and summing the bounds over the features gives the rank of that inner-product matrix (`U` in the source), which is at most $m$.

## Remarks

The source says that with a limited number of neurons, and so a limited number of embedding dimensions, there is a trade-off between representing different features, and that the bound on each capacity means many features are either ignored altogether or else allocated a full dimension orthogonal to all the others, according to how much each matters to the loss.
