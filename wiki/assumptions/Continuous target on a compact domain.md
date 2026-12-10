---
type: assumption
summary: The target is a continuous sequence-to-sequence function on a compact domain, with no structure assumed beyond continuity.
axis: target
source: "[[yun2020transformers]]"
locator: "Section 3, the class of target functions"
review: draft
---

The target is a continuous map from a compact domain of $\mathbb{R}^{d\times n}$ — the space of input sequences of $n$ tokens with $d$ features each — to $\mathbb{R}^{d\times n}$, with no structure assumed beyond continuity. The domain is compact, so the target is bounded and uniformly continuous on it; nothing is assumed of its smoothness, and no symmetry of the target is assumed either. In [[yun2020transformers]] the class of targets is written `\mathcal{F}_{\rm CD}`, and the distance in which the approximation is measured is the $L_p$ distance over inputs,

$$\mathsf{d}_p(f_1, f_2) := \left(\int \lVert f_1(\mathbf{X}) - f_2(\mathbf{X})\rVert_p^p \, \mathrm{d}\mathbf{X}\right)^{1/p},$$

for $1 \leq p < \infty$, where $\mathbf{X}$ ranges over the domain.

> [!notation]
> - $\mathbf{X}$ — an input sequence: a matrix in $\mathbb{R}^{d\times n}$ whose columns are the embeddings of the $n$ tokens.
> - $\mathsf{d}_p$ — the $L_p$ distance between two sequence-to-sequence functions, the $p$-th root of the integral over inputs of the $p$-th power of the norm of their difference.

```quote
Towards this, we define $\mathcal{F}_{\rm CD}$ to be the set of all continuous functions that map a compact domain in $\mathbb{R}^{d\times n}$ to $\mathbb{R}^{d\times n}$. [...] Note that $\mathcal{F}_{\rm CD}$ does not have the restriction of permutation equivariance as in $\mathcal{F}_{\rm PE}$, but any $f\in\mathcal{F}_{\rm CD}$ is defined on a compact domain instead of the whole $\mathbb{R}^{d\times n}$.
```

## Remarks

- The same compactness condition is used by [[hu2025universal]], whose Theorem 3.3 states the target as a continuous function of compact support; there the approximation is measured in the $L_p$ norm over the inputs, the same distance up to notation.
- Continuity alone is what makes the approximation possible at a fixed width: without a compact domain a continuous map can be unbounded and no finite network approximates it uniformly.
- The assumption says nothing about how the target is labelled or sampled: it is a condition on the target function alone.
