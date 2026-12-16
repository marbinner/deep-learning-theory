---
type: assumption
summary: "The input coordinates follow a stationary first-order autoregressive process with correlation rho between adjacent coordinates, so their covariance is Toeplitz with entries rho to the distance in absolute value."
axis: data
source: "[[wortsman2026random]]"
locator: "Section 4.2, Eqs. (4.4)-(4.5)"
review: draft
---

The coordinates $x_k$ of an input follow the stationary first-order autoregressive process

$$x_k = \rho x_{k-1} + \varepsilon_k, \qquad k \in [d],$$

with $\rho \in (0,1)$ and independent centered innovations $\varepsilon_k$ of variance $1/(1-\rho^2)$, so that $\operatorname{Var}(x_k)=1$. The covariance is the Toeplitz matrix

$$\Sigma_{jk} = \mathbb{E}[x_j x_k] = \rho^{|j-k|}.$$

```quote
As a second example, we now consider a case in which $x$ follows an auto-regressive structure common in sequence modeling. The simplest such example is stationary autoregressive Process of order one (a.k.a. AR(1) process):

$$x_{k}=\rho x_{k-1}+\varepsilon_{k},\quad k\in[d],$$

(4.4)

where $\varepsilon_{k}$ are i.i.d centered random variables with variance $\frac{1}{1-\rho^{2}}$ so that ${\rm Var}(x_{k})=1$, and $0<\rho<1$ is a parameter. Note that the $\rho\to 0^{+}$ limit corresponds to the isotropic setting.

The covariance of AR(k) processes are Toeplitz matrices (see, e.g Appendix 3 in (Potters and Bouchaud, 2020)): A matrix $\Sigma\in\mathbb{R}^{d\times d}$ such that its entry $\Sigma_{jk}$ depends on the difference $|j-k|$. In the AR(1) case:

$$\Sigma_{jk}=\mathbb{E}\left[x_{j}x_{k}\right]=\rho^{|j-k|},$$

(4.5)
```

> [!notation]
> - $\rho$ — the correlation parameter of the autoregressive process, in $(0,1)$.
> - $\varepsilon_k$ — the innovation at coordinate $k$, i.i.d. centered with variance $1/(1-\rho^2)$.

## Remarks

- The parameter $\rho$ controls how quickly correlations decay with the distance $|j-k|$; as $\rho\to 0^+$ the model tends to isotropic inputs.
- This covariance is the alternative to the spike covariance in [[Spiked covariance model (definition)]]; the source shows that masked self-supervised ridge regression and PCA compare differently on the two.
