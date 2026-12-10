---
type: result
summary: Online SGD on a two-layer network recovers the individual directions of an orthogonal multi-index target whose link has a quadratic and a higher-order Hermite component, with near-linear sample complexity.
rigor: proved
kind: theorem
provenance: published
source: "[[ren2024learning]]"
locator: "Theorem 2.1"
models: ["[[Two-layer network]]"]
assumes: ["[[Orthogonal multi-index target]]", "[[Isotropic Gaussian covariates]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the inputs be standard Gaussian and the target an orthogonal multi-index model $f_\star(x) = \sum_{i=1}^P g({v_i^\star}^\top x)$ with $\log^{C} d \le P \le d$ for a large universal constant $C$, orthonormal directions ${v_1^\star}, \dots, {v_P^\star}$ and a link $g$ whose Hermite expansion starts at degree $2$ and has its next non-zero coefficient at degree $L_1 \ge 3$. Train a two-layer network of width $m = \tilde\Theta(P)$ by online SGD on the first layer followed by a ridge regression on the output layer, on $N_2 = \tilde\Theta\!\bigl(P^2/(\varepsilon_1^2 \delta^2)\bigr)$ samples, with the failure probability $\delta$ in $(\exp(-\log^C d), 1)$ and with the step size and the number of steps $T$ of Theorem 2.1, which the theorem gives as $\eta = \tilde\Theta\!\bigl(\varepsilon_1^2 \delta / (P d P^{L_1/2 - 1})\bigr)$ and $T = \tilde O\!\bigl(P^{L_1/2 - 1}/(\eta \varepsilon_1^4 \delta)\bigr)$ up to factors that depend only on the link. Then the mean squared loss at the end of training is at most $\varepsilon_1$ with probability at least $1 - O(\delta)$. Since $N_2 \ll T$, the total number of samples is $T = \tilde{O}(d P^{L_1 - 1})$, near-linear in the ambient dimension $d$; the paper's remark states that this matches learning $P$ single-index models with the relevant subspace known in advance, except that the noise scales with $d$, up to logarithmic terms.

```quote
Consider the setting and algorithm described above. [...] Suppose that $\log^{C}d\leq P\leq d$ and $\{{\bm{v}}_{k}^{*}\}_{k\in[P]}$ are orthonormal. [...] Then, there exists some $\lambda>0$ such that at the end of training, we have $\mathcal{L}_{\mathrm{MSE}}(\bm{a},\bm{V})\leq\varepsilon_{*}$ with probability at least $1-O(\delta_{\mathop{\mathbb{P\/}}})$. [...] the total number of samples needed is $T=\tilde{O}_{\phi}(dP^{L-1})$
```

> [!notation]
> - $P$ — the number of relevant directions of the target. Here $P$ counts directions, not parameters.
> - ${v_i^\star}$ — the $i$-th ground-truth direction of the target.
> - $g$ — the link function of the target, a Hermite series; the paper's symbol is a phi.
> - $L_1$ — the degree of the next non-zero Hermite coefficient of the link, $L_1 \ge 3$. Here $L_1$ is a degree, not the depth.
> - $N_2$ — the number of samples of one online-SGD pass. Here $N_2$ is a sample size, not an embedding dimension.
> - $\varepsilon_1$ — the accuracy of the mean squared loss at the end of training.
> - $\delta$ — the failure probability of the statement.
> - $T$ — the number of online-SGD steps; since $N_2 \ll T$, it is also the total number of samples.
> - $C$ — the large universal constant in the range $\log^{C} d \le P \le d$ of the number of directions.

## Proof

The main theorem is Theorem 2.1 of the source; the analysis is a gradient flow on the population correlation loss (Section 3) that online SGD tracks, with a two-stage structure: the quadratic component first recovers the subspace spanned by the directions, and the degree-$L_1$ component then separates the individual directions.

## Remarks

- The two stages are the point: with only the degree-$2$ component, rotational invariance leaves the individual directions unidentifiable, and it is the degree-$L_1$ term that breaks the symmetry and recovers each ${v_i^\star}$.
- The sample complexity $T = \tilde{O}(d P^{L_1 - 1})$ is near-linear in $d$ and, up to logarithmic terms, matches the benchmark of $P$ single-index models with the relevant subspace known, except that the noise scales with the ambient dimension $d$; this is the conjecture the paper sets out to prove.
- Orthogonality of the directions is assumed; the paper notes the task is hard when the directions are not near-orthogonal and leaves the general case open.
- The source writes the link as a phi, its degree as `L`, the pass size as `N`, the accuracy as `ε` with a star, the step size as `η`, the big-O subscript as a phi, and the universal constant as `C`. This note renames the link to $g$, the degree to $L_1$, the pass size to $N_2$ and the accuracy to $\varepsilon_1$, keeps `η` as the wiki's learning rate and the universal constant as $C$, because the wiki reserves those letters for other quantities; the big-O subscripts that depend on the link are described in prose.