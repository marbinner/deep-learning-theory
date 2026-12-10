---
type: assumption
aliases: [Orthogonal multi-index target]
summary: The target is a sum of link functions of P orthonormal directions, with a link whose Hermite expansion starts at degree 2.
axis: target
source: "[[ren2024learning]]"
locator: "Assumption 1"
review: draft
---

The target is an orthogonal multi-index model $f_\star(x) = \sum_{i=1}^P g({v_i^\star}^\top x)$ on a standard Gaussian input, where the directions ${v_1^\star}, \dots, {v_P^\star}$ are orthonormal and the link $g$ has a Hermite expansion that starts at degree $2$ and whose next non-zero coefficient is at degree $L_1 \ge 3$: $g = \hat g_2 \mathrm{He}_2 + \hat g_{L_1} \mathrm{He}_{L_1} + \sum_{\ell > L_1} \hat g_\ell \mathrm{He}_\ell$ with $\hat g_2, \hat g_{L_1} = \Omega(1)$, where $\mathrm{He}_\ell$ is the degree-$\ell$ normalized Hermite polynomial.

```quote
We assume the input ${\bm{x}}$ follows the standard Gaussian distribution $\mathcal{N}\left(0,\bm{I}_{d}\right)$ and the target function has form $f_{*}({\bm{x}})=\sum_{k=1}^{P}\phi({\bm{v}}_{k}^{*}\cdot{\bm{x}}),$ where $\log^{C}d\leq P\leq d$ for a large universal constant $C>0$, $\{{\bm{v}}_{k}^{*}\}_{k=1}^{P}$ are orthonormal and $\phi:\mathbb{R}\to\mathbb{R}$ is the link function. [...] Let $h_{k}$ denote the degree-$k$ normalized Hermite polynomial [...] (IE structure) For some constant $L>2$, $\phi(z)=\hat{\phi}_{2}h_{2}(z)+\hat{\phi}_{L}h_{L}(z)+\sum_{l>L}\hat{\phi}_{l}h_{l}(z)$. (IE regularity) $\hat{\phi}_{2},\hat{\phi}_{L}=\Omega(1)$ and $\left\|\phi^{\prime}\right\|_{L^{2}}^{2}\leq C_{\phi}^{2}$ for some constant $C_{\phi}>0$.
```

> [!notation]
> - $P$ — the number of relevant directions of the target. Here $P$ counts directions, not parameters.
> - ${v_i^\star}$ — the $i$-th ground-truth direction of the target.
> - $g$ — the link function of the target, a Hermite series; the paper's symbol is a phi.
> - $L_1$ — the degree of the next non-zero Hermite coefficient of the link, $L_1 \ge 3$. Here $L_1$ is a degree, not the depth.
> - $\hat g_\ell$ — the $\ell$-th Hermite coefficient of the link of the target.
> - $\mathrm{He}_\ell$ — the degree-$\ell$ normalized Hermite polynomial; the paper writes it as a lower-case `h`.

## Remarks

- When the link's first non-zero coefficient is at degree $2$, rotational invariance makes only the subspace spanned by the directions recoverable; the higher-order terms are what make the individual directions identifiable, which is why [[ren2024learning]] needs the degree-$L_1$ term.
- Orthogonality of the directions is essential to the proof; the paper says the task is hard in general when they are not near-orthogonal, and conjectures that a hierarchical structure across orders would let online SGD learn them sequentially.
- It is the target of [[Online SGD recovers the directions of an orthogonal multi-index target]].