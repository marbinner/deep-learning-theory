---
type: assumption
summary: For each conditioning value, the conditional distribution is a Gaussian mixture whose components all share one isotropic variance.
axis: data
source: "[[jin2025stagewise]]"
locator: "Assumption 3.1, A2"
review: draft
---

For each conditioning value $c$, the conditional density is a Gaussian mixture,
$$q(u \mid c) = \sum_{k=1}^{M(c)} \rho_k^{(c)} \mathcal{N}\bigl(u; \mu_k^{(c)}, \varsigma_c^2 I_d\bigr), \qquad \rho_k^{(c)} \ge 0, \quad \sum_k \rho_k^{(c)} = 1, \quad \varsigma_c < 1.$$
Every component has the same isotropic covariance $\varsigma_c^2 I_d$; the components differ only in weight $\rho_k^{(c)}$ and mean $\mu_k^{(c)}$.

```quote
(A2) Conditional Distribution.
For each $y$, we model the conditional distribution as a Gaussian mixture:

$$p({\bm{x}}\mid y)=\sum_{k=1}^{K(y)}\pi_{k}^{(y)}\,\mathcal{N}({\bm{x}};{\bm{\mu}}_{k}^{(y)},\sigma^{2}_{y}{\mathbf{I}}_{d}),$$

where $\pi_{k}^{(y)}\geq 0$, $\sum_{k}\pi_{k}^{(y)}=1$, and $\sigma_{y}<1$.
This multimodal formulation makes it theoretically possible to analyze the impact of CFG sampling on diversity.
For notational simplicity, we omit subscripts and superscripts associated with $y$ when no confusion arises.
```

> [!notation]
> - $u$ — a data point in $\mathbb{R}^d$.
> - $q$ — a density on the data space: the conditional, unconditional, or noised distribution that the formula names.
> - $c$ — a conditioning value.
> - $M$ — the number of Gaussian components in the conditional mixture; the source writes `$K(y)$`.
> - $\rho_k$ — the weight of component $k$; the source writes `$\pi_k$`.
> - $\mu_k$ — the mean of component $k$.
> - $\varsigma$ — the common component standard deviation for condition $c$; the source writes `$\sigma_y$`.
