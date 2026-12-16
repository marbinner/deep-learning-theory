---
type: assumption
aliases: [Sub-Gaussian linear model]
summary: Linear regression on a Hilbert space whose whitened inputs have independent sub-Gaussian coordinates and whose noise is sub-Gaussian with constant variance.
axis: [data, target]
source: "[[bartlett2020benign]]"
locator: "Definition 1"
models: ["[[Linear regression]]"]
review: draft
---

Fix a separable Hilbert space $\mathbb{H}$. The data are $n$ independent pairs $(x_i, y_i)$ with $x_i \in \mathbb{H}$ and $y_i \in \mathbb{R}$, both of mean zero. Let $\Sigma = \mathbb{E}[x x^\top]$ have spectral decomposition $\Sigma = V \Lambda V^\top$, and write

$$x = V \Lambda^{1/2} z,$$

where the components of $z$ are independent $\varsigma_x$-sub-Gaussian random variables. Let $\theta^\star \in \mathbb{H}$ minimise $\mathbb{E}(y - x^\top \theta)^2$, and write $\zeta = y - x^\top \theta^\star$. Conditional on $x$, the noise $\zeta$ has mean zero, conditional variance at least $\sigma^2$, and is $\upsilon$-sub-Gaussian. Almost surely, the projection of the training inputs on the orthogonal complement of any eigenvector of $\Sigma$ spans an $n$-dimensional space.

```quote
A linear regression problem in a separable Hilbert space $\mathbb{H}$ is defined by a random covariate vector $x\in\mathbb{H}$ and outcome $y\in\mathbb{R}$. [...] the covariance operator $\Sigma=\mathbb{E}[xx^{\top}]$ and [...] the optimal parameter vector [...] $x$ and $y$ are mean zero; [...] $x=V\Lambda^{1/2}z$, where $\Sigma=V\Lambda V^{\top}$ is the spectral decomposition of $\Sigma$ and $z$ has components that are independent $\sigma_{x}^{2}$-subgaussian with $\sigma_{x}$ a positive constant; [...] the conditional noise variance is bounded below by some constant $\sigma^{2}$ [...] $y-x^{\top}\theta^{\ast}$ is $\sigma_{y}^{2}$-subgaussian, conditionally on $x$ [...] almost surely, the projection of the data $X$ on the space orthogonal to any eigenvector of $\Sigma$ spans a space of dimension $n$.
```

> [!notation]
> - $\mathbb{H}$ — the separable Hilbert space in which the inputs live.
> - $\Lambda$ — the diagonal matrix of the eigenvalues of $\Sigma$.
> - $V$ — the orthogonal matrix whose columns are the eigenvectors of $\Sigma$.
> - $z$ — the whitened input, with independent sub-Gaussian components.
> - $\varsigma_x$ — the sub-Gaussian parameter of the whitened input components.
> - $\upsilon$ — the sub-Gaussian parameter of the label noise, conditional on the input.
> - $\theta^\star$ — the coefficient vector that minimises the expected squared error.
> - $\zeta$ — the label noise, $y - x^\top \theta^\star$.

## Remarks

This is Definition 1 of [[bartlett2020benign]], with the source's `\theta^{*}` written $\theta^\star$. The source's Assumption 5, that the projection on the orthogonal complement of an eigenvector spans $n$ dimensions, guarantees that many interpolating solutions exist. It is satisfied when the inputs and labels are jointly Gaussian with $\operatorname{rank}(\Sigma) > n$.
