---
type: definition
kind: procedure
summary: Stochastic extragradient for a variational inequality in which the extrapolation and update steps reuse the same random sample of the operator.
axis: algorithm
source: "[[yoon2026same]]"
locator: "Section 1.1, Eq. (S-SEG) and the paragraph after it"
review: draft
---

**Same-sample stochastic extragradient** (S-SEG) is the variant of [[Independent-sample stochastic extragradient]] in which one sample $\xi_{i_k}$ is reused in both half-steps. For a regularizer $g$ on the closed convex set $\mathcal{C}$ (the indicator of $\mathcal{C}$ when $g$ is the constraint alone), at step $k$,

$$\hat z_k=\operatorname{prox}_{\hat\gamma_k g}\!\left(z_k-\hat\gamma_k\,F(z_k;\xi_{i_k})\right),$$

and then

$$z_{k+1}=\operatorname{prox}_{\gamma_k g}\!\left(z_k-\gamma_k\,F(\hat z_k;\xi_{i_k})\right),$$

with the same sample $\xi_{i_k}$ in both lines, where $\operatorname{prox}_{\gamma g}$ is the proximal operator of $\gamma g$ and $\gamma_k,\hat\gamma_k>0$ are step sizes. When $g$ is zero and $\mathcal{C}$ is the whole space there is no projection; for the constrained variational inequality of the source, $g$ is the indicator of $\mathcal{C}$ and the proximal operator is $\Pi_{\mathcal{C}}$. The source writes the iterate as $x_k$.

```quote
In particular, same-sample SEG (S-SEG) which uses a shared sample $\xi_{i_{k}}=\xi_{\hat{i}_{k}}$ across the two steps, can follow trajectories entirely different from those of I-SEG on different stochastic monotone VIPs (Figure 1).
```

> [!notation]
> - $z$ — the iterate at step $k$; the source writes $x_k$.
> - $\hat z$ — the extrapolated point at step $k$; the source writes $\hat x_k$.
> - $\xi$ — the random sample index; the same sample is used in both steps of iteration $k$.
> - $\gamma$ — the update step size; $\hat\gamma$ is the extrapolation step size; both are positive.
> - $\mathcal{C}$ — the closed convex feasible set.
> - $F$ — the operator of the variational inequality.
> - $\operatorname{prox}$ — the proximal operator.
> - $\Pi$ — the Euclidean projection onto $\mathcal{C}$.
> - $g$ — the convex regularizer of the variational inequality, or the indicator of $\mathcal{C}$ for the constrained problem.

## Remarks

- Reusing the sample makes the update approximate an implicit update of the sampled operator at that step ([[mishchenko2020revisiting]], Section 2), but also makes the second sampled evaluation biased for the mean operator at the extrapolated point ([[yoon2026same]], Section 2.2.3).
- The source's experiments and theory show that this bias can help or hurt depending on the problem; [[Neither sampling rule dominates stochastic extragradient]] records the two-sided comparison.
