---
type: assumption
summary: The edges of the limiting eigenvalue density are separated and regular, and the density stays bounded below on each bulk component away from its edges.
axis: data
source: "[[knowles2014anisotropic]]"
locator: "Definition 2.7"
review: draft
---

For a fixed positive constant $\rho$, an edge $k = 1,\dots,2p$ is regular if $a_k \ge \rho$, $\min_{l \ne k}\lvert a_k - a_l\rvert \ge \rho$, and $\min_i\lvert \vartheta_k + \chi_i^{-1}\rvert \ge \rho$, where $a_k$ are the critical values of the function whose inverse characterizes the Stieltjes transform at the critical points $\vartheta_k$, and $\chi_i$ are the distinct nonzero eigenvalues of $\Sigma$; the third condition gives the square-root behavior of the density near $a_k$. Every bulk component is regular: for every fixed $\rho' > 0$, the density is bounded below by a positive constant on the component with its edges cut off by $\rho'$.

```quote
Fix $\tau>0$.

- (i)

We say that the edge $k=1,\dots,2p$ is regular if

$$a_{k}\;\geqslant\;\tau\,,\qquad\min_{l\neq k}\lvert a_{k}-a_{l}\rvert\;\geqslant\;\tau\,,\qquad\min_{i}\lvert x_{k}+s_{i}^{-1}\rvert\;\geqslant\;\tau\,.$$

(2.14)

- (ii)

We say that the bulk component $k=1,\dots,p$ is regular if for any fixed $\tau^{\prime}>0$ there exists a constant $c\equiv c_{\tau,\tau^{\prime}}>0$ such that the density11
1
[...]
of $\varrho$ in $[a_{2k}+\tau^{\prime},a_{2k-1}-\tau^{\prime}]$ is bounded form below by $c$.
```

> [!notation]
> - $\rho$ — a positive constant fixing the distance from the spectrum and the edges.
> - $\chi_i$ — the distinct nonzero eigenvalues of $\Sigma$, in decreasing order; the source writes them `s_i`.
> - $\vartheta_k$ — the critical points of the function whose inverse characterizes the Stieltjes transform; the source writes them `x_k`.
> - $a_k$ — the critical values of that function.
> - $\varrho$ — the asymptotic eigenvalue density of the sample covariance model.

## Remarks

- The source calls the edges of the limiting density by symbols that appear only in its definition quoted above.
