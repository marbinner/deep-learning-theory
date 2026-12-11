---
type: assumption
summary: The score of the data is differentiable and has a finite second moment under the data distribution.
axis: data
source: "[[song2020sliced]]"
locator: "Appendix B.2, Assumption 1"
review: draft
---

The [[score function|score]] $r$ of the data is differentiable and has a finite second moment under $\mathcal{D}$.

```quote
The following regularity conditions are needed for integration by parts and identifiability.

Assumption 1 (Regularity of score functions). The model score function $\mathbf{s}_{m}(\mathbf{x})$ and data score function $\mathbf{s}_{d}(\mathbf{x})$ are both differentiable. They additionally satisfy $\mathbb{E}_{p_{d}}[\left\lVert\mathbf{s}_{m}(\mathbf{x})\right\rVert_{2}^{2}]<\infty$ and $\mathbb{E}_{p_{d}}[\left\lVert\mathbf{s}_{d}(\mathbf{x})\right\rVert_{2}^{2}]<\infty$.
```

## Remarks

- The source states the data and the model parts of Assumption 1 in one sentence. This note records the data part; the model part, with the boundary condition, is [[Differentiable model score with a decaying boundary term]].
- The source writes the data score `s_d` and the data density `p_d`; this note writes $r$.