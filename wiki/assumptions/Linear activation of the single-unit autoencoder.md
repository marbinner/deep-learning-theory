---
type: assumption
summary: "The activation of the tied single-unit autoencoder is the identity, so the reconstruction is linear in the shared weight vector."
axis: architecture
source: "[[medinamoreira2026hidden]]"
locator: "Section 3"
review: draft
---

The activation function of the tied single-unit autoencoder is linear: $\varphi(h)=h$ for every $h\in\mathbb R$.

```quote
For the masked objective (3), we likewise consider a linear activation, set $\lambda_{R}=0$, and average over masks. Write $\bm{w}=\sqrt{dQ}\,\bm{r}$, with $Q\geq 0$ and $\|\bm{r}\|=1$, and let $\Sigma=\operatorname{diag}(\gamma_{1}^{\star},\ldots,\gamma_{d}^{\star})+\beta\bm{u}^{\star}(\bm{u}^{\star})^{\top}/d$ be the population covariance conditional on the planted direction and coordinate variances.
```

> [!notation]
> - $h$ — the pre-activation of the single hidden unit.

## Remarks

- The quoted passage also sets the ridge coefficient to zero and averages over masks; those objective conditions are recorded separately in the statements that use this assumption.
- Linearity of the activation makes the unmasked reconstruction equivalent to PCA; the paper shows the masked objective is not equivalent to PCA under heterogeneous coordinate noise.
