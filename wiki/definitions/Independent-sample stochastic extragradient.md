---
type: definition
kind: procedure
summary: Stochastic extragradient for a variational inequality in which the extrapolation and update steps draw independent random samples of the operator.
axis: algorithm
source: "[[yoon2026same]]"
locator: "Section 1.1, Eq. (I-SEG) and the paragraph after Eq. (S-SEG)"
review: draft
---

**Independent-sample stochastic extragradient** (I-SEG) is a stochastic method for finding a solution of a variational inequality with operator $F$ on a closed convex set $\mathcal{C}$. For a regularizer $g$ on $\mathcal{C}$ (the indicator of $\mathcal{C}$ when there is only a constraint), at step $k$ it draws independent random indices $\xi_{i_k}$ and $\xi_{\hat i_k}$, computes the extrapolated point with the first sample,

$$\hat z_k=\operatorname{prox}_{\hat\gamma_k g}\!\left(z_k-\hat\gamma_k\,F(z_k;\xi_{i_k})\right),$$

and then updates with the second sample evaluated at the extrapolated point,

$$z_{k+1}=\operatorname{prox}_{\gamma_k g}\!\left(z_k-\gamma_k\,F(\hat z_k;\xi_{\hat i_k})\right),$$

where $\operatorname{prox}_{\gamma g}$ is the proximal operator of $\gamma g$ and $\gamma_k,\hat\gamma_k>0$ are step sizes. For a constrained problem with $g$ the indicator of $\mathcal{C}$, the proximal operator is the Euclidean projection $\Pi_{\mathcal{C}}$, which is how the source writes it. The source writes the iterate as $x_k$ and its two step sizes as $\gamma_k,\hat\gamma_k$.

```quote
Here independent-sample SEG (I-SEG) selects independent random indices $i_{k},\hat{i}_{k}$ from $[n]=\{1,\dots,n\}$ in the extrapolation and update steps,
and there is a large body of convergence theory for I-SEG and its extensions [35, 79, 36, 46, 24, 18, 34, 6, 9].
```

> [!notation]
> - $z$ — the iterate at step $k$; the source writes $x_k$.
> - $\hat z$ — the extrapolated point at step $k$; the source writes $\hat x_k$.
> - $\xi$ — the random sample index; the two samples used in one iteration are drawn independently.
> - $\gamma$ — the update step size; $\hat\gamma$ is the extrapolation step size; both are positive.
> - $\mathcal{C}$ — the closed convex feasible set.
> - $F$ — the operator of the variational inequality.
> - $\operatorname{prox}$ — the proximal operator.
> - $\Pi$ — the Euclidean projection onto $\mathcal{C}$.
> - $g$ — the convex regularizer, or the indicator of $\mathcal{C}$ for the constrained problem.

## Remarks

- Independence is between the two samples used at one iteration, not necessarily across iterations; the source draws every index independently from $[n]$.
- The difference from [[Same-sample stochastic extragradient]] is exactly the sample in the second line: here $F(\hat z_k;\xi_{\hat i_k})$ uses a fresh sample rather than the sample that produced $\hat z_k$.
