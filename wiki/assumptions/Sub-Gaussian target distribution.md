---
type: assumption
summary: "The target distribution has a sub-Gaussian tail: the expectation of the exponential of the squared norm over a fixed constant is at most two."
axis: data
source: "[[gao2026local]]"
locator: "Assumption 2.1"
review: draft
---

The target distribution $P$ has a sub-Gaussian tail with parameter $\kappa > 0$: the expectation under $P$ of the exponential of the squared Euclidean norm of a draw divided by $\kappa^2$ is at most two.

```quote
Assumption 2.1 (Sub-Gaussianity).

For a fixed $K>0$, the target belongs to [...]

$\mathcal{P}(K)=\{P:\mathbb{E}_{P}\exp(\|Y\|_{2}^{2}/K^{2})\leq 2\}.$ [...]
```

> [!notation]
> - $P$ — the target distribution: the law of one observation of the data, a probability law on $\mathbb{R}^d$.
> - $\kappa$ — the tail parameter of the sub-Gaussian target: the scale at which the exponential moment is bounded by two. The source writes it `K`; the wiki reserves $K$ for a kernel.

## Remarks

- The source writes the draw `Y` and the class `\mathcal{P}(K)`; this note writes the condition on a draw in words and names the class in the results that use it, because the wiki reserves `Y` for the output of a model.
- The bound $2$ on the exponential moment is a normalization: any bound of the form "the expectation of the exponential of the squared norm over the parameter squared is at most a constant" gives the same class after enlarging $\kappa$ by a constant factor. The same letter $\kappa$ names the density lower bound of [[Holder density bounded away from zero on the unit cube]]; the two conditions are never assumed at once, since the cube class need not have a light tail.
- A sub-Gaussian target has a finite second moment, so [[Finite second moment of the data distribution]] holds for it; the converse fails, since a heavy-tailed distribution with a finite second moment is not sub-Gaussian.
- The condition restricts the tail of the data distribution alone and says nothing of its shape: a target may be singular, multimodal or supported on a lower-dimensional set, as long as its tail is light enough.
- The source uses the condition to bound the spatial region that a ReLU network has to cover at each noise scale and to bound the initialization term of the sampling error (Section 5.2, Section 7.3).