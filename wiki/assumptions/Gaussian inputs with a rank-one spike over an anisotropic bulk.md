---
type: assumption
aliases: [Spiked anisotropic Gaussian inputs, Rank-one spike over a bulk]
summary: The rows of the input matrix are independent draws from a Gaussian whose covariance is a bounded, possibly anisotropic and ill-conditioned bulk plus a rank-one spike of strength n to the nu.
axis: data
source: "[[young2026onestep]]"
locator: "Section 2.1"
models: ["[[Spiked covariance model]]", "[[Two-layer network]]"]
review: draft
---

The rows $x_1, \dots, x_n$ of the $n \times d$ input matrix $X$ are independent draws from $\mathcal{N}(0, \Sigma)$ with

$$\Sigma = \Sigma_\mathrm{B} + n^{2\nu} q q^\top,$$

where $q$ is a fixed unit direction, the **spike**, and $\Sigma_\mathrm{B}$ is the **bulk covariance**: its rows' bulk part $X_B$ has i.i.d. rows $\mathcal{N}(0, \Sigma_\mathrm{B})$ with $\lVert \Sigma_\mathrm{B} \rVert = O(1)$ and no lower bound on its smallest eigenvalue, so the bulk may be anisotropic, ill-conditioned or singular. The spike exponent satisfies $0 \le \nu < 1/2$: $\nu = 0$ is a bounded spike and dropping the spike term gives the unspiked case. Two independent copies $X$ and $\widetilde X$ are drawn from this model, one to compute the gradient and one to evaluate the features.

```quote
Here $q\in\mathbb{S}^{d-1}$ is a deterministic spike direction, and $z,\widetilde{z}\sim\mathcal{N}(0,I_{n})$ are independent standard Gaussian vectors. The rows of the background (or bulk) matrices $X_{B}$ and $\widetilde{X}_{B}$ are i.i.d. $\mathcal{N}(0,\Sigma_{B})$ with $\|\Sigma_{B}\|_{\mathrm{op}}=O(1)$, independent of $z$ and $\widetilde{z}$. Note that we place no lower bound on the smallest eigenvalue of $\Sigma_{B}$, so the bulk can be anisotropic and ill-conditioned. Hence, each row of $X$ and $\widetilde{X}$ has covariance $\Sigma=\Sigma_{B}+n^{2\nu}qq^{\top}$, with $0\leq\nu<1/2$. Taking $\nu=0$ gives a bounded spike, and dropping the spike term gives the unspiked case.
```

> [!notation]
> - $\Sigma_\mathrm{B}$ — the bulk covariance: the part of the input covariance that is not the spike, with its operator norm bounded and no lower bound on its spectrum; the source writes it `\Sigma_B`.
> - $q$ — the spike direction: the unit vector along which the input covariance carries the extra variance $n^{2\nu}$.
> - $\nu$ — the spike exponent: the spike adds $n^{2\nu}$ to the variance along $q$, with $0 \le \nu < 1/2$.
> - $\widetilde X$ — the second, independent copy of the input matrix, on which the trained features are evaluated.

## Remarks

- This is the input model of [[young2026onestep]]; the source draws it in Section 2.1 and every theorem after it holds under it. It is the spiked model of [[Spiked covariance model (definition)]] with a spike whose strength grows with the sample size and an arbitrary bounded bulk in place of the identity, so it allows an ill-conditioned or singular bulk that the isotropic-bulk results do not.
- The isotropic case with $\Sigma_\mathrm{B} = I_d$ and $\nu = 0$ is [[Isotropic Gaussian covariates]]; the source restricts to the isotropic bulk in its result on the maximal-update scale, for any $0 \le \nu < 1/2$.
- The source writes the bulk as `Σ_B` and the spike direction as `q`; this wiki writes the bulk $\Sigma_\mathrm{B}$ and quotes the source's `q` as code where needed.