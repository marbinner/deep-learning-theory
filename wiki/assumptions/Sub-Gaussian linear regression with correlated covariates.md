---
type: assumption
aliases: [Sub-Gaussian design with correlated covariates]
summary: Linear regression in p dimensions with a sub-Gaussian design whose covariance need not have independent coordinates, and centred independent noise.
axis: [data, target]
source: "[[tsigler2022benign]]"
locator: "Sections 2.1 and 2.2"
uses: ["[[Effective rank of a covariance]]"]
models: ["[[Linear regression]]"]
review: draft
---

The data matrix $X \in \mathbb{R}^{n \times p}$ has rows drawn independently from a distribution on $\mathbb{R}^p$ with mean zero and covariance $\Sigma = \operatorname{diag}(\nu_1, \dots, \nu_p)$, where $\nu_1 \ge \dots \ge \nu_p > 0$. Write $Z = X \Sigma^{-1/2}$. The rows of $Z$ are isotropic, centred and independent, and each is sub-Gaussian with sub-Gaussian norm $\varpi$. The labels are $y = X \theta^\star + \xi$, where the entries of $\xi$ are independent, centred and have variance $\psi^2$.

> [!notation]
> - $\varpi$ — the sub-Gaussian norm of a whitened input.
> - $\psi$ — the standard deviation of an entry of the label noise.
> - $Z$ — the whitened data matrix, $X \Sigma^{-1/2}$.
> - $\xi$ — the vector of label noise.

## Remarks

The source works with [[more parameters than samples]], $p > n$, which is a condition of its own: a result in this setting names it beside this one.

This is the setting of Sections 2.1 and 2.2 of [[tsigler2022benign]], with the source's `\sigma_x` written $\varpi$ and its noise variance `v_{\varepsilon}^{2}` written $\psi^2$. Unlike [[Sub-Gaussian linear regression]], it does not require the coordinates of a whitened input to be independent; independence is replaced by the sub-Gaussian norm of the whole row. That is what allows the results to cover correlated covariates and kernel regression.
