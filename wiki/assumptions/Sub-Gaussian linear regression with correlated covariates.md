---
type: assumption
aliases: [Sub-Gaussian design with correlated covariates]
summary: Linear regression in p dimensions with a sub-Gaussian design whose whitened inputs need not have independent coordinates, and centred i.i.d. noise independent of the data.
axis: [data, target]
source: "[[tsigler2022benign]]"
locator: "Sections 2.1 and 2.2; Appendix G"
uses: ["[[Effective rank of a covariance]]"]
models: ["[[Linear regression]]"]
review: draft
---

The data matrix $X \in \mathbb{R}^{n \times p}$ has rows drawn independently and identically from a distribution on $\mathbb{R}^p$ with mean zero and covariance $\Sigma = \operatorname{diag}(\nu_1, \dots, \nu_p)$, where $\nu_1 \ge \dots \ge \nu_p > 0$. Write $Z = X \Sigma^{-1/2}$. The rows of $Z$ are isotropic, centred, independent and identically distributed, and each is sub-Gaussian with sub-Gaussian norm $\varpi$. The labels are $y = X \theta^\star + \xi$, where the entries of $\xi$ are independent and identically distributed, centred and have variance $\psi^2$, and $\xi$ is independent of $X$.

```quote
We assume that the data set consists of $n$ i.i.d. vectors sampled from some distribution on $\mathbb{R}^{p}$, whose mean is zero. Throughout the paper $x$ denotes an independent draw from that distribution.
[...]
Our results depend on the spectrum of the covariance matrix $\Sigma=\mathbb{E}[xx^{\top}]$. We fix an orthonormal basis in which $\Sigma$ is diagonal:

$$\Sigma=\operatorname{\mathrm{diag}}(\lambda_{1},\lambda_{2},\dots,\lambda_{p}),$$

(1)

where $\lambda_{1}\geq\lambda_{2}\geq\dots\geq\lambda_{p}$ is the non-increasing sequence of eigenvalues of $\Sigma$.

We assume sub-Gaussianity: denote $Z:=X\Sigma^{-1/2}$ (whitened data matrix). Rows of $Z$ are isotropic centered i.i.d. random vectors. We assume that rows of $Z$ are sub-Gaussian with sub-Gaussian norm $\sigma_{x}$ as defined in Appendix A.1.
[...]
Denote $y\in\mathbb{R}^{n}$ to be the vector whose coordinates are noisy measurements of the values of an unknown function in the corresponding data points. We assume that the true function is linear with coefficients $\theta^{*}\in\mathbb{R}^{p}$, i.e.,

$$y=X\theta^{*}+\varepsilon,$$

where $\varepsilon$ is the noise vector. We assume that components of $\varepsilon$ are i.i.d. centered random variables with variance $v_{\varepsilon}^{2}$.
[...]
Since $\varepsilon$ is independent of $X$, taking expectation in $\varepsilon$ only leaves the trace in the numerator:
```

> [!notation]
> - $\varpi$ — the sub-Gaussian norm of a whitened input.
> - $\psi$ — the standard deviation of an entry of the label noise.
> - $Z$ — the whitened data matrix, $X \Sigma^{-1/2}$.
> - $\xi$ — the vector of label noise.

## Remarks

The source works with [[more parameters than samples]], $p > n$, which is a condition of its own: a result in this setting names it beside this one.

This is the setting of Sections 2.1 and 2.2 of [[tsigler2022benign]], with the source's `\lambda_i` written $\nu_i$, its `\sigma_x` written $\varpi$, its `\varepsilon` written $\xi$, and its noise variance `v_{\varepsilon}^{2}` written $\psi^2$. The source uses that the noise is independent of $X$ in Appendix G (Variance), and notes in the introduction that its results do not hold in a misspecified setting where the noise is not independent from the data. Unlike [[Sub-Gaussian linear regression]], it does not require the coordinates of a whitened input to be independent; independence is replaced by the sub-Gaussian norm of the whole row. That is what allows the results to cover correlated covariates and kernel regression.
