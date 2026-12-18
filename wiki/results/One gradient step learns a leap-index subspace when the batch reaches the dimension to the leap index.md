---
type: result
summary: With a batch of the order of the dimension to the leap index and a learning rate growing with the width, one full-batch gradient step on the first layer leaves every neuron with a non-vanishing component in the target's index subspace.
rigor: proved
kind: theorem
provenance: published
source: "[[dandi2023how]]"
locator: "Theorem 5"
models: ["[[Two-layer network]]"]
assumes: ["[[Multi-index model (definition)]]", "[[Noiseless labels]]", "[[Smooth link with bounded derivatives]]", "[[Isotropic Gaussian covariates]]", "[[Smooth activation with zero Gaussian mean]]", "[[Symmetrized initialization with a zero output]]", "[[Squared loss]]", "[[One full-batch gradient step then ridge regression on a fresh batch]]", "[[Sample size at least the dimension to the leap index]]"]
shows: ["[[Non-vanishing captured fraction]]"]
quantity: ["[[Captured fraction of a weight]]"]
about: ["[[Feature learning after one gradient step]]", "[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the inputs be [[Isotropic Gaussian covariates|isotropic Gaussian]], $x \sim \mathcal{N}(0, I_d)$, let the labels be $y = f^\star(x)$ with no noise ([[Noiseless labels]]), and let the target be a [[Multi-index model (definition)|multi-index model]] $f^\star(x) = g(Ux)$ with a fixed number $r$ of orthonormal directions, [[Leap index|leap index]] $q \ge 1$ and a link that satisfies [[Smooth link with bounded derivatives]], and let the network be a two-layer network of width $m$ whose activation $\varphi$ satisfies [[Smooth activation with zero Gaussian mean]] and has a non-zero $q$-th Hermite coefficient. Train it from the [[Symmetrized initialization with a zero output]] by [[One full-batch gradient step then ridge regression on a fresh batch]], with the single step taken on the [[Squared loss]] at learning rate

$$\eta = m\, d^{(q - 1)/2}$$

on a batch of $n = \Omega(d^q)$ samples ([[Sample size at least the dimension to the leap index]]). Then with probability tending to one, for every unit $i$,

$$\frac{\lVert \varpi_i \rVert^2}{\lVert w_i \rVert^2} \ge \Xi_i,$$

where $\varpi_i$ is the projection of the unit's first-layer weight $w_i$ onto the target's index subspace, $\Xi_1, \dots, \Xi_m$ are independent copies of a random variable with positive mean that does not depend on the dimension, and the projections $\varpi_i$ lie in the subspace spanned by the leading singular vectors of the target's degree-$q$ component up to an error of order $\mathrm{polylog}(d)/\sqrt{d}$; when the width is at least the number of those singular vectors, the projections span that subspace. The step therefore [[Non-vanishing captured fraction|learns features]] on the target.

```quote
Assume that the $\ell$-th Hermite coefficient $\mu_{\ell}$ of $\sigma$ is nonzero, and set the learning rate [...] Then, with probability at least $1-ce^{-c\log(d)^{2}}$, there exists a random variable $X$ independent of $d$ with positive expectation such that [...] where $X_{1},\dots,X_{p}$ are i.i.d copies of $X$. Further, let $\bm{u}_{1}^{\star},\dots,\bm{u}_{r_{\ell}}^{\star}$ be the higher-order singular vectors of $C_{\ell}^{\star}$, and define [...] Then, the projections $\bm{\pi}_{i}^{1}$ asymptotically belong to $V_{\ell}^{\star}$, in the sense that there exists a constant $c$ such that [...] and for $p\geq r_{\ell}$, they span the space $V_{\ell}^{\star}$.
```

> [!notation]
> - $\Xi_i$ — the random lower bound of Theorem 5 for unit $i$ (the source's $X_i$): the squared norm of the target's degree-$q$ Hermite component contracted with the unit's initial direction in $q-1$ of its slots, divided by the squared initial projection to the power $q-1$; it is independent of $d$ and has positive mean; the captured fraction is bounded below by it, not equal to it in the limit.
> - $\varpi_i$ — the projection of the first-layer weight of unit $i$ onto the target's index subspace.
> - $\mathrm{polylog}(d)$ — a polynomial in $\log d$.

## Proof

In the source, by Proposition 28 and the estimates after it: up to an error of order $\mathrm{polylog}(d)/\sqrt{d}$, the projection of the updated weight is a fixed multiple of the degree-$q$ Hermite component contracted with the initial weight, while the norm of the updated weight stays bounded, so their ratio is bounded below by a random variable of positive mean (Appendix B.5). The last part, that the projections span the subspace, is the rank argument at the end of the same proof.

## Remarks

- The learning rate grows with the width and with a power of the dimension, and the batch grows as a power of the dimension set by the target. Both are needed for the step to move the weights into the target's subspace; the other side of the batch-size threshold is [[One gradient step learns no target direction below a batch of the dimension to the leap index]].
- The theorem is about the weights, not about the loss: it says that the step puts every neuron partly inside the target's subspace, and it does not by itself give a bound on the generalization error. [[dandi2023how]] bounds that error separately: in the proportional regime $n, m = \Theta(d)$, when the target's first Hermite component is non-zero, its informal Theorem 10 (full statement in Appendix C.2) says that, under its Assumption 6 on the size of the second-layer minimizer, the training and generalization errors of one step equal those of the conditional Gaussian features, which map to a linear model in the subspace orthogonal to the learned direction, so only the linear part of the target in that subspace is fitted (Theorem 10 and Corollary 11 of the source).
- The statement is for one step. The source also proves that further steps with a batch of order $d$ add the directions that are linearly connected to those already learned (Theorem 7), which needs the polynomial activation and target of its Assumption 3.
- The source writes the width as `p`, the leap index as `\ell`, the learning rate exponent as an alpha and the projections as $\pi_i^1$; this note writes the width $m$, the leap index $q$ and the projections $\varpi_i$, because $p$ is the number of parameters, $\ell$ the loss and $\pi$ the circle ratio in this wiki's notation.
- On [[Feature learning in deep non-linear networks]]: The open problem asks when gradient descent learns a feature that a fixed feature map cannot represent; this theorem proves that, for a two-layer network on an isotropic Gaussian multi-index target with leap index $q$, one full-batch gradient step at learning rate $\eta = m\, d^{(q-1)/2}$ on a batch of $n = \Omega(d^q)$ samples leaves every unit's weight with a captured fraction bounded below by $\Xi_i$ in the target's index subspace — a batch-size threshold for the one-step training rule at $d^{q}$: the source's Theorems 4 and 5 bound the captured fraction from above and from below on either side of $d^{q}$ and call the pair matching, but leave a gap between $d^{q}$ minus any positive power and $d^{q}$; the subspace learned is that of the target's degree-$q$ component, which the source notes might be a strict subspace of the full target subspace, and the negative side is [[One gradient step learns no target direction below a batch of the dimension to the leap index]].
