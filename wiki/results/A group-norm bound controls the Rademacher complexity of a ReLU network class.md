---
type: result
summary: The Rademacher complexity of the class of depth-d ReLU networks whose group norm is at most gamma is at most gamma times a width factor to the power d minus one times the Rademacher complexity of a linear predictor class.
rigor: proved
kind: theorem
provenance: published
source: "[[neyshabur2015norm]]"
locator: "Theorem 1"
assumes: []
independent-of: [target, initialization, regime]
architectures: ["[[Multilayer perceptron]]"]
quantity: ["[[Rademacher complexity (definition)]]"]
about: ["[[Rademacher complexity]]"]
review: draft
---

Fix a sample $x_1, \ldots, x_n$ of inputs in $\mathbb{R}^{d}$, a depth $L \ge 1$ and a width $m$, and let $1 \le p < \infty$, $q \ge 1$ and $\Gamma \ge 0$ be given. The layer-wise group norm of a layered ReLU network is the product over the layers of the $\ell_{p,q}$ norms of the weight matrices, written `\gamma_{p,q}(W)` in the source's notation, and the class consists of the functions computed by depth-$L$ ReLU networks of width at most $m$ whose layer-wise group norm is at most $\Gamma$. Then the [[Rademacher complexity (definition)]] of this class is at most

$$\Gamma \left(2 m^{[1/p^\star - 1/q]_+}\right)^{L-1} \mathcal{R}^{\mathrm{linear}},$$

where $\mathcal{R}^{\mathrm{linear}}$ is the Rademacher complexity of the $d$-dimensional linear predictors with unit $\ell_p$ norm on the same sample, and $p^\star$ is the conjugate exponent $1/p^\star + 1/p = 1$. The second, explicit bound the source gives holds only for $1 \le p \le 2$.

```quote
Theorem 1 . For any $d,q\geq 1$ , any $1\leq p<\infty$ and any set $S=\{x_{1},\dots,x_{m}\}\subseteq\mathbb{R}^{D}$ : $\mathcal{R}_{m}(\mathcal{N}_{\gamma_{p,q}\leq\gamma}^{d,H,\sigma_{\textsc{relu}}}) \leq\gamma\left(2H^{[\frac{1}{p^{\star}}-\frac{1}{q}]_{+}}\right)^{(d-1)}\mathcal{R}^{\text{linear}}_{m,p,D}$ [...] where the second inequalities hold only if $1\leq p\leq 2$ , $\mathcal{R}^{\text{linear}}_{m,p,D}$ is the Rademacher complexity of $D$ -dimensional linear predictors with unit $\ell_{p}$ norm with respect to a set of $m$ samples and $p^{\star}$ is such that $\frac{1}{p^{\star}}+\frac{1}{p}=1$ .
```

> [!notation]
> - $q$ — the exponent of the $\ell_q$ norm taken over the units of each layer in the layer-wise group norm; the source writes `$q$` for it.
> - $\Gamma$ — the upper bound on the layer-wise group norm of the network; the source writes `$\gamma$` for it.
> - $\mu$ — the upper bound on the overall group norm of the network, the $\ell_q$ norm over the nodes of the $\ell_p$ norms of the incoming weights of each node (equation (3) of the source); the source writes `$\mu$` for it.
> - $p^\star$ — the conjugate exponent of $p$, $1/p^\star + 1/p = 1$; the source writes `$p^{*}$` for it.
> - $\mathcal{R}^{\mathrm{linear}}$ — the Rademacher complexity of the $d$-dimensional linear predictors with unit $\ell_p$ norm on the sample; the source writes `$\mathcal{R}^{\text{linear}}_{m,p,D}$` for it.

## Proof

In the source, Theorem 1 is proved by induction on the depth $L$: each layer multiplies the Rademacher complexity by at most $2m^{[1/p^\star - 1/q]_+}$, and the base case is the bound on the linear predictors. The proof is in Appendix A of the paper.

## Remarks

- The bound is stated for the hypothesis class of norm-constrained networks, not for a network trained by an algorithm; the source states no condition on the objective or the algorithm, so both are left out, a gap in the note and no claim.
- The depth-$L$ ReLU network class of width $m$ whose layer-wise group norm is at most $d^{1/p} n^{1/p+1/q} m^{-(L-2)[1/p^\star - 1/q]_+}$ shatters the $n = 2^{d}$ points $\{\pm 1\}^{d}$ with unit margin for any $p, q \ge 1$ and any depth $L \ge 2$ (Theorem 3 of the source); when $1/p + 1/q < 1$ and $L \ge 3$, that norm bound decreases as the width $m$ grows, so the width dependence of Theorem 1 is unavoidable in that regime.
- When $q \le p^\star$ (that is, $1/p + 1/q \ge 1$), the dependence on the width $m$ disappears and the bound depends only on the magnitude of the weights; the source states this width-independent form as Corollary 2.
- The same bound, restated for the overall group norm of equation (3) of the source, holds for the class whose overall group norm is at most $\mu$, with $\mu^{L}$ in place of $\Gamma$ and an $L^{-1/q}$ factor per layer; the source states this in the second half of Theorem 1.