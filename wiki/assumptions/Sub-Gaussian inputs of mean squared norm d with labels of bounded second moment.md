---
type: assumption
summary: The pair of an input and its label is sub-Gaussian with a constant that does not grow with the input dimension, the mean squared norm of the input is the dimension, and the label has a bounded second moment.
axis: data
source: "[[glasgow2026uniform]]"
locator: "Section 2.3, Assumption Regularity (ii)"
review: draft
---

The data distribution $\mathcal{D}$ on pairs $(x,y)\in\mathbb{R}^d\times\mathbb{R}$ is sub-Gaussian with constant $C_{\mathrm{reg}}$, with $\mathbb{E}\lVert x\rVert^2=d$ and $\mathbb{E}\,y^2\leq C_{\mathrm{reg}}$.

> [!notation]
> - $C_{\mathrm{reg}}$ — the regularity constant of the source, which bounds the activation, the data and the initial weights.

```quote
The distribution $\mathcal{D}$ on the data $(x,y)\in\mathbb{R}^{d}\times\mathbb{R}$ is $C_{\text{reg}}$-subgaussian, $\mathbb{E}_{\mathcal{D}}\|x\|^{2}=d$, and $\mathbb{E}_{\mathcal{D}}y^{2}\leq C_{\text{reg}}$.
```

## Remarks

- Standard Gaussian inputs with sub-Gaussian labels meet the condition ([[Isotropic Gaussian covariates]]). The coordinates need not be independent.
