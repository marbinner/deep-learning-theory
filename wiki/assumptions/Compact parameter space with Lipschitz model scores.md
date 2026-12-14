---
type: assumption
summary: The parameter space is compact, and the Jacobian of the model score and the outer product of the score with itself are Lipschitz in the parameters with square-integrable constants.
axis: architecture
source: "[[song2020sliced]]"
locator: "Appendix B.3, Assumptions 6 and 7"
uses: ["[[Score function]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The parameter space of the model is compact. For every pair of parameter values $\theta_1, \theta_2$ in it, the Jacobian of the model [[score function|score]] and the outer product of the score with itself are Lipschitz continuous in the parameters, in the Frobenius norm, with Lipschitz constants that are functions of the input whose squares have finite expectation under the data distribution:

$$\lVert \nabla_x r_{\theta_1}(x) - \nabla_x r_{\theta_2}(x)\rVert_{\mathrm{F}} \leq \kappa_1(x)\,\lVert \theta_1 - \theta_2\rVert, \qquad \lVert r_{\theta_1}(x)r_{\theta_1}(x)^\top - r_{\theta_2}(x)r_{\theta_2}(x)^\top\rVert_{\mathrm{F}} \leq \kappa_2(x)\,\lVert \theta_1 - \theta_2\rVert,$$

with $\mathbb{E}_{x\sim\mathcal{D}}[\kappa_1(x)^2] < \infty$ and $\mathbb{E}_{x\sim\mathcal{D}}[\kappa_2(x)^2] < \infty$.

> [!notation]
> - $\kappa_1(x)$, $\kappa_2(x)$ — the two Lipschitz constants of the condition, functions of the input: how fast the Jacobian of the score, and how fast the outer product of the score with itself, may change with the parameters at the input $x$.
> - $\mathrm{F}$ — the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
The parameter space $\Theta$ is compact.

[...]

Both $\nabla_{\mathbf{x}}\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})$ and $\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})^{\intercal}$ are Lipschitz continuous in terms of Frobenious norm, i.e., $\forall{\boldsymbol{\theta}}_{1}\in\Theta,{\boldsymbol{\theta}}_{2}\in\Theta$, $\left\lVert\nabla_{\mathbf{x}}\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})-\nabla_{\mathbf{x}}\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\right\rVert_{F}\leq L_{1}(\mathbf{x})\left\lVert{\boldsymbol{\theta}}_{1}-{\boldsymbol{\theta}}_{2}\right\rVert_{2}$ and $\left\lVert\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})^{\intercal}-\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})^{\intercal}\right\rVert_{F}\leq L_{2}(\mathbf{x})\left\lVert{\boldsymbol{\theta}}_{1}-{\boldsymbol{\theta}}_{2}\right\rVert_{2}$. In addition, we require $\mathbb{E}_{p_{d}}[L_{1}^{2}(\mathbf{x})]<\infty$ and $\mathbb{E}_{p_{d}}[L_{2}^{2}(\mathbf{x})]<\infty$.
```

## Remarks

- The source states compactness and Lipschitz continuity as Assumptions 6 and 7, in the appendix that proves consistency. This note keeps them together because the consistency result uses both.
- The source's `L_1` and `L_2` are the Lipschitz constants, not losses; this note writes them $\kappa_1(x)$ and $\kappa_2(x)$ as functions of the input, as the source does, and says in words what they bound. `$L$` is the depth of a network in this wiki and `$L_2$` is a norm of a function, so the source's letters are not free here.
- The source writes the parameter space `Θ`; `$\Theta$` is the neural tangent kernel in this wiki, so this note says "the parameter space" in words. It writes the parameters `θ` and the data density `p_d`; this note writes $\theta$ and $\mathcal{D}$.