---
type: assumption
summary: The parameter space is compact, and the Jacobian of the model score and the outer product of the score with itself are Lipschitz in the parameters with square-integrable constants.
axis: architecture
source: "[[song2020sliced]]"
locator: "Appendix B.3, Assumptions 6 and 7"
uses: ["[[Score function]]"]
review: draft
---

The parameter space $\Theta$ is compact. The Jacobian of the model [[score function|score]] and the outer product of the score with itself are Lipschitz continuous in the parameters, in the Frobenius norm, with Lipschitz constants that are functions of the input with finite second moments under the data distribution.

```quote
The parameter space $\Theta$ is compact.

[...]

Both $\nabla_{\mathbf{x}}\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})$ and $\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})^{\intercal}$ are Lipschitz continuous in terms of Frobenious norm, i.e., $\forall{\boldsymbol{\theta}}_{1}\in\Theta,{\boldsymbol{\theta}}_{2}\in\Theta$, $\left\lVert\nabla_{\mathbf{x}}\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})-\nabla_{\mathbf{x}}\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\right\rVert_{F}\leq L_{1}(\mathbf{x})\left\lVert{\boldsymbol{\theta}}_{1}-{\boldsymbol{\theta}}_{2}\right\rVert_{2}$ and $\left\lVert\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})^{\intercal}-\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})^{\intercal}\right\rVert_{F}\leq L_{2}(\mathbf{x})\left\lVert{\boldsymbol{\theta}}_{1}-{\boldsymbol{\theta}}_{2}\right\rVert_{2}$. In addition, we require $\mathbb{E}_{p_{d}}[L_{1}^{2}(\mathbf{x})]<\infty$ and $\mathbb{E}_{p_{d}}[L_{2}^{2}(\mathbf{x})]<\infty$.
```

## Remarks

- The source states compactness and Lipschitz continuity as Assumptions 6 and 7, in the appendix that proves consistency. This note keeps them together because the consistency result uses both.
- The source's `L_1` and `L_2` are the Lipschitz constants, not losses; this note does not rename them, and it says in words what they bound.