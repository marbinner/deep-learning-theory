---
type: result
summary: There is a smooth function with smoothness constants polynomial in the dimension for which gradient descent from a uniform initialization on a cube stays away from any local minimum for exponentially many steps.
rigor: proved
kind: theorem
provenance: published
source: "[[du2017gradient]]"
locator: "Section 4, Theorem 4.1"
assumes: ["[[Gradient descent (definition)]]", "[[Uniform initialization on a cube]]", "[[The training objective is smooth in the sense of the escape-time analysis]]"]
independent-of: [data, target, architecture, regime]
review: draft
---

There is a training objective $\mathcal{L}$ on $\mathbb{R}^p$ whose value, the constant of its Lipschitz gradient and the constant of its Lipschitz Hessian are all at most polynomial in $p$, and for an initialization drawn from the uniform distribution on the cube $[-1,1]^p$, [[Gradient descent (definition)|gradient descent]] with any constant step size $\eta$ at most the reciprocal of the constant of the Lipschitz gradient stays $\Omega(1)$ away from every local minimum of $\mathcal{L}$ for every number of steps up to $\mathrm{e}^{\Omega(p)}$, with probability one. On the same function [[Negative-curvature descent method|perturbed gradient descent]] finds a point within any prescribed distance of a local minimum in a number of iterations polynomial in $p$ and in the reciprocal of that distance, with probability at least $1-\mathrm{e}^{-p}$. Corollary 4.3 of the source extends the negative half to every initialization distribution that puts mass at least $1-\delta$ in an $\ell_\infty$ ball, with the conclusion holding with probability at least $1-\delta$, the centred Gaussian initialization included.

```quote
Suppose the initialization point is uniformly sampled from $[-1,1]^{d}$. There exists a function $f$ defined on $\mathbb{R}^{d}$ that is $B$-bounded, $\ell$-gradient Lipschitz and $\rho$-Hessian Lipschitz with parameters $B,\ell,\rho$ at most $\mathrm{poly}(d)$ such that: [...] with probability one, gradient descent with step size $\eta\leq 1/\ell$ will be $\Omega(1)$ distance away from any local minima for any $T\leq e^{\Omega(d)}$. [...] for any $\epsilon>0$, with probability $1-e^{-d}$, perturbed gradient descent (Algorithm 1) will find a point $x$ such that $\left\|x-x^{*}\right\|_{2}\leq\epsilon$ for some local minimum $x^{*}$ in $\mathrm{poly}(d,\frac{1}{\epsilon})$ iterations.
```

> [!notation]
> - $\mathrm{poly}$ — a quantity bounded by a polynomial of the quantities written in its argument.

## Proof

The source proves it in Section 4 and in the appendix, by a construction with $2^p$ symmetric local minima at the points $(\pm c, \ldots, \pm c)$ and [[Strict saddle|saddles]] at $(\pm c, \ldots, \pm c, 0, \ldots, 0)$, one pair of coordinates at a time. Gradient descent leaving the $i$-th saddle takes $\kappa^i$ steps for a factor $\kappa > 1$, so leaving all $p$ of them takes $\kappa^p$ steps; an occasional random perturbation of the parameters, added when the gradient norm is small and enough steps have passed since the last perturbation, makes every one of the $p$ escapes cost about the same.

> [!notation]
> - $c$ — the common value of the coordinates at the local minima of the construction.
> - $\kappa$ — the factor by which the number of steps to leave a saddle grows from one saddle of the chain to the next.

## Remarks

- The source writes the dimension `d`, the objective `f`, the smoothness constants `B`, `ℓ` and `ρ` and the number of steps `T`; the wiki writes $p$ and $\mathcal{L}$, and leaves the three smoothness constants without letters, since the statement only needs that all three are polynomial in $p$.
- The lower bound is for one constructed function and not for the loss of a network. Its local minima lie outside the initialization region, and the source states in Section 6 that whether gradient descent is slow when a local optimum lies inside the region is left open.
- The statement and [[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]] are about the same iteration and do not contradict each other: the first says that the initializations that converge to a strict saddle are few, the second that the number of steps to leave one can be exponential. Measure zero bounds the set, not the time.
- The positive half is a quotation of another paper's theorem, as [[du2017gradient]] states it; that paper is not opened for this wiki.