---
type: assumption
summary: Near the true parameter, the second parameter derivatives of the model log-density and of the products of its first derivatives are Lipschitz in the parameters, with square-integrable constants.
axis: architecture
source: "[[song2020sliced]]"
locator: "Appendix B.4, Assumption 9"
uses: ["[[Score function]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Near the true parameter $\theta^\star$, for every pair of parameters $\theta_1, \theta_2$ near it, the second derivatives with respect to the parameters of the second partial derivatives of the model log-density, and of the products of its first partial derivatives, are Lipschitz continuous in the parameters in the Frobenius norm. The Lipschitz constants are functions of the input whose squares have finite expectation under the data distribution, for every pair of input coordinates:

$$\lVert \nabla_\theta^2\, \partial_i\partial_j g_{\theta_1}(x) - \nabla_\theta^2\, \partial_i\partial_j g_{\theta_2}(x)\rVert_{\mathrm{F}} \leq \mu_{ij}(x)\,\lVert \theta_1 - \theta_2\rVert,$$

$$\lVert \nabla_\theta^2\big(\partial_i g_{\theta_1}(x)\, \partial_j g_{\theta_1}(x)\big) - \nabla_\theta^2\big(\partial_i g_{\theta_2}(x)\, \partial_j g_{\theta_2}(x)\big)\rVert_{\mathrm{F}} \leq \nu_{ij}(x)\,\lVert \theta_1 - \theta_2\rVert,$$

with $\mathbb{E}_{x\sim\mathcal{D}}[\mu_{ij}(x)^2] < \infty$ and $\mathbb{E}_{x\sim\mathcal{D}}[\nu_{ij}(x)^2] < \infty$.

> [!notation]
> - $\mu_{ij}(x)$, $\nu_{ij}(x)$ — the two Lipschitz constants of the condition for the input coordinates $i$ and $j$: how fast the second parameter derivatives of the model log-density, and of the products of its first parameter derivatives, may change with the parameters at the input $x$.
> - $\mathrm{F}$ — the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.
> - $g_\theta$ — the log-density of the model with parameters $\theta$, the function whose score is $r_\theta$; $\partial_i$ is the partial derivative with respect to the $i$-th input coordinate. Its normalizing constant does not enter.

```quote
Assumption 9 (Lipschitz smoothness on second derivatives) .

For ${\boldsymbol{\theta}}_{1}$, ${\boldsymbol{\theta}}_{2}$ near ${\boldsymbol{\theta}}^{*}$, and $\forall i,j$,

$\displaystyle\left\lVert\nabla_{\boldsymbol{\theta}}^{2}\partial_{i}\partial_{j}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})-\nabla_{\boldsymbol{\theta}}^{2}\partial_{i}\partial_{j}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\right\rVert_{F}$
$\displaystyle\leq M_{ij}(\mathbf{x})\left\lVert{\boldsymbol{\theta}}_{1}-{\boldsymbol{\theta}}_{2}\right\rVert_{2}$

$\displaystyle\left\lVert\nabla_{\boldsymbol{\theta}}^{2}\partial_{i}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})\partial_{j}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{1})-\nabla_{\boldsymbol{\theta}}^{2}\partial_{i}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\partial_{j}l_{m}(\mathbf{x};{\boldsymbol{\theta}}_{2})\right\rVert_{F}$
$\displaystyle\leq N_{ij}(\mathbf{x})\left\lVert{\boldsymbol{\theta}}_{1}-{\boldsymbol{\theta}}_{2}\right\rVert_{2}$

and

$\displaystyle\mathbb{E}_{p_{d}}[M_{ij}^{2}(\mathbf{x})]<\infty,\quad\mathbb{E}_{p_{d}}[N_{ij}^{2}(\mathbf{x})]<\infty,\quad\forall i,j$.
```

## Remarks

- The source states this condition in the appendix that proves asymptotic normality, as Assumption 9, under the words "For the proof of asymptotic normality we need the following extra assumptions" (Appendix B.4): it is what Theorem 3 adds to the consistency conditions. [[The score matching estimator is consistent]] does not name it among its conditions: the corollary's own words say "similar assumptions used in Theorem 2 and Theorem 3", and the paper does not say which of the two theorems' assumptions each half of the corollary uses.
- The source's `M_{ij}` and `N_{ij}` are the two Lipschitz constants and are not the matrices of [[Matrix sensing (definition)]]; this note writes them $\mu_{ij}(x)$ and $\nu_{ij}(x)$, functions of the input as the source's are. `$L$` is the depth of a network and `$L_2$` a norm of a function in this wiki, so the source's letters are not free.
- The source writes the model log-density as `l_m`, the parameters `θ` and the data density `p_d`; this note writes $g_\theta$, $\theta$ and $\mathcal{D}$, because `$l$` is the index of a layer in this wiki. The two Lipschitz conditions bound, in turn, the second parameter derivatives of $\partial_i\partial_j g_\theta$ and of the product $\partial_i g_\theta\, \partial_j g_\theta$.