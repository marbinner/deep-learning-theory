---
type: assumption
summary: The feature vectors are i.i.d. centered Gaussian with a positive definite covariance whose largest eigenvalue is bounded and whose inverse eigenvalues have a bounded moment.
axis: data
source: "[[montanari2019generalization]]"
locator: "Assumption 1"
review: draft
---

The $n$ feature vectors are independent draws $x_i \sim \mathcal{N}(0,\Sigma_n)$ in $\mathbb{R}^{p}$, where $\Sigma_n$ is symmetric and positive definite. There exist constants $C_\Sigma>0$ and $\varepsilon>0$ such that

$$\lambda_{\max}(\Sigma_n)\le C_\Sigma, \qquad \frac{1}{p}\sum_{i=1}^{p}\left(\frac{1}{\tau_i}\right)^{1+\varepsilon}\le C_\Sigma,$$

where $\tau_1\ge\dots\ge\tau_p>0$ are the eigenvalues of $\Sigma_n$.

```quote
Denote $\lambda_{\max}({\boldsymbol{\Sigma}}_{n})=\lambda_{1}({\boldsymbol{\Sigma}}_{n})$. There exist constants $\lambda_{\textsf{M}},L>0,$ and $\varepsilon>0$ such that $\lambda_{\max}({\boldsymbol{\Sigma}}_{n})\leq\lambda_{\textsf{M}}\,,$ and $\frac{1}{p}\sum_{i=1}^{p}\left(\frac{1}{\lambda_{i}({\boldsymbol{\Sigma}}_{n})}\right)^{1+\varepsilon}\leq L.$
```

> [!notation]
> - $\tau_i$ — the $i$-th largest eigenvalue of $\Sigma_n$.
> - $C_\Sigma$ — the bound on the largest eigenvalue and on the inverse-eigenvalue moment.
> - $\varepsilon$ — the exponent in the inverse-eigenvalue moment.

## Remarks

- The source writes the eigenvalues as `\lambda_i` and the two constants as `\lambda_{\textsf{M}}` and `L`; this note writes them $\tau_i$ and $C_\Sigma$, since $\lambda$ is the penalty strength in this wiki and $L$ the depth.
- The assumption lets the covariance have a wide spectrum but keeps its largest eigenvalue bounded and prevents too many eigenvalues from being extremely small.
- The label law is a separate condition, [[Continuous single-index label probability with full support]], and the limiting spectral measure is fixed by [[Convergent covariance spectrum and signal alignment]].
