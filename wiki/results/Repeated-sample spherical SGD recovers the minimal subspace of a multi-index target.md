---
type: result
summary: With width proportional to the number of target directions, repeated-sample spherical SGD weakly recovers the subspace in O(d) or O(d log^2 d) steps, spanning the minimal subspace for exponent one.
rigor: proved
kind: theorem
provenance: published
source: "[[arnaboldi2024repetita]]"
locator: "Theorem 4"
assumes: ["[[Multi-index model (definition)]]", "[[Isotropic Gaussian covariates]]", "[[Noiseless labels]]", "[[Polynomially bounded link]]", "[[Dimension tending to infinity]]", "[[Two-layer network (definition)]]", "[[Uniform spherical first layer with a fixed random-sign readout]]", "[[Analytic activation with non-vanishing gradient moments]]", "[[Repeated-sample spherical SGD]]", "[[Independent inner step size per neuron]]", "[[Correlation loss]]"]
uses: ["[[Polynomial generative exponent]]", "[[Minimal subspace of a multi-index target]]"]
models: ["[[Multi-index models]]", "[[Two-layer network]]"]
about: ["[[Data reuse in multi-index learning]]"]
review: draft
---

Let the inputs be standard Gaussian in $\mathbb{R}^d$ and let the target be a noiseless multi-index model with $r$ orthonormal index directions and a link of at most polynomial growth. Train a two-layer network by repeated-sample spherical SGD with one fresh example per step, inner step size $\rho = \rho_0/d$ chosen independently for each unit from a symmetric absolutely continuous distribution, first-layer weights uniform on the unit sphere, a fixed random-sign readout and an analytic activation with polynomially bounded derivatives and non-vanishing Gaussian moment conditions, with the correlation loss.

Fix $\delta > 0$. There exist constants $\gamma_0(\delta)$ and $M(\delta)$ such that for width $m \ge M(\delta)r$ the following holds. If $\ell_p^\star = 1$, choose $\gamma = \gamma_0(\delta)/d$ and run for $T = M(\delta)d$ steps; if $\ell_p^\star = 2$, choose $\gamma = \gamma_0(\delta)/(d\log d)$ and run for $T = M(\delta)d\log^2 d$ steps. Then with probability at least $1-\delta$ there is a step $t \le T$ at which a positive proportion of the hidden units have projections on the target subspace of norm bounded away from zero. Further, when $\ell_p^\star = 1$, the projections of the units at that step span the minimal subspace $U^\star$ of the target.

```quote
Let $\delta>0$, and $\Pi^{\star}$ the projection operator on $V^{\star}$. There exists constants $\gamma_{0}(\delta),C(\delta)$ depending only on $\delta$ such that if we take $p\geq C(\delta)k$ and

- •

if $\ell_{p}^{\star}=1$, $\gamma=\gamma_{0}(\delta)d^{-1}$ and $T=C(\delta)d$,

- •

if $\ell_{p}^{\star}=2$, $\gamma=\gamma_{0}(\delta)(d\log(d))^{-1}$ and $T=C(\delta)d\log(d)^{2}$,

then with probability $1-\delta$, there exists a $t\leq T$ such that at least a positive proportion of the vectors $\mathbf{w}_{t,i}$ satisfy $\mathinner{\!\left\lVert\Pi^{\star}\mathbf{w}_{t,i}\right\rVert}\geq\eta$.
Further, if $\ell_{p}^{\star}=1$, then the vectors $\{\Pi^{\star}\mathbf{w}_{t,i}\}_{i\in[p]}$ span the minimal subspace $U^{\star}$.
```

> [!notation]
> - $\gamma_0(\delta)$ — the prefactor of the outer learning rate.
> - $M(\delta)$ — the constant that bounds the number of steps, written $C(\delta)$ in the source.
> - $T$ — the total number of steps of the run.
> - $\rho_0$ — the prefactor of the inner step size, before the independent draw per unit.
> - $U^\star$ — the minimal subspace of the target.
> - $\delta$ — the failure probability.
> - $\rho$ — the inner step size of the repeated-sample spherical update.
> - $\ell_p^\star$ — the minimal directional polynomial generative exponent of the multi-index target.

## Proof

The source proves Theorem 4 in Appendix B using the single-neuron analysis of Theorem 2 with independent inner step sizes: each unit sees a different perturbation and therefore a different polynomial transformation of the label, and the sign of the transformation gives a positive derivative of the overlap dynamics at zero. A positive fraction of units then aligns with the target subspace in the stated time, and the directional polynomial generative exponents of the directions in $U^\star$ are the minimum.

## Remarks

- The theorem concerns a positive proportion of first-layer units, not the whole first layer, and a fixed target subspace of $r = O_d(1)$ directions. The width must be at least a constant times $r$, with a constant that depends on the failure probability $\delta$.
- The source writes the width as `p`, the number of target directions as `k`, the inner prefactor of unit $j$ as $\rho_{0,j}$, and the target's projection as `\Pi^*` on the subspace `V^*`. This note uses the wiki's width $m$ and number of directions $r$ and calls the target span the index subspace; the minimal subspace $U^\star$ keeps the source's name.
- The source states that it expects its results to extend to the general optimizer without the spherical normalization, and that for a multi-index target it chooses the inner step size independently per neuron (Assumption 5). The theorem does not say that the whole index subspace is recovered when $\ell_p^\star = 1$; it says the projections span $U^\star$, which can be a proper subspace of the index subspace.
