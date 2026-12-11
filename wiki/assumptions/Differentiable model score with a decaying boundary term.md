---
type: assumption
summary: For every parameter value the model score is differentiable with a finite second moment, and its product with the data density vanishes at infinity.
axis: architecture
source: "[[song2020sliced]]"
locator: "Appendix B.2, Assumptions 1 and 3"
uses: ["[[Score function]]"]
review: draft
---

For every parameter value $\theta$, the [[score function|score]] $r_\theta$ of the model is differentiable and has a finite second moment under $\mathcal{D}$, and the product $\rho(x)r_\theta(x)$ tends to zero as $\lVert x\rVert\to\infty$.

```quote
The following regularity conditions are needed for integration by parts and identifiability.

Assumption 1 (Regularity of score functions). The model score function $\mathbf{s}_{m}(\mathbf{x})$ and data score function $\mathbf{s}_{d}(\mathbf{x})$ are both differentiable. They additionally satisfy $\mathbb{E}_{p_{d}}[\left\lVert\mathbf{s}_{m}(\mathbf{x})\right\rVert_{2}^{2}]<\infty$ and $\mathbb{E}_{p_{d}}[\left\lVert\mathbf{s}_{d}(\mathbf{x})\right\rVert_{2}^{2}]<\infty$.

Assumption 2 (Regularity of projection vectors). The projection vectors satisfy $\mathbb{E}_{p_{\mathbf{v}}}[\left\lVert\mathbf{v}\right\rVert^{2}_{2}]<\infty$, and $\mathbb{E}_{p_{\mathbf{v}}}[\mathbf{v}\mathbf{v}^{\intercal}]\succ 0$.

Assumption 3 (Boundary conditions). $\forall{\boldsymbol{\theta}}\in\Theta,\lim_{\left\lVert\mathbf{x}\right\rVert\rightarrow\infty}\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})p_{d}(\mathbf{x})=0$.
```

## Remarks

- The boundary term that must vanish is the product of the data density and the model score, so it is a condition on the model family and on the data density together. This note records it on the `architecture` because it must hold for every parameter value; the data part of Assumption 1 is [[Smooth data density with a finite score moment]].
- The source writes the model score `s_m`, the data density `p_d` and the parameter space `Θ`; this note writes $r_\theta$, $\rho$ and $\theta$. The quoted block also states Assumption 2 on projection vectors, which is [[Projection vectors with a positive definite second moment]] and is not part of this condition.