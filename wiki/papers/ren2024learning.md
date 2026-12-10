---
type: paper
title: "Learning Orthogonal Multi-Index Models: A Fine-Grained Information Exponent Analysis"
authors: [Yunwei Ren, Jason D. Lee]
year: 2024
venue: "NeurIPS 2025"
arxiv: "2410.09678"
summary: Proves that online SGD on a two-layer network recovers the individual directions of an orthogonal multi-index target whose link function has a quadratic and a higher-order Hermite component, with near-linear sample complexity.
review: draft
---

## What it shows

- Studies the orthogonal multi-index target $f_\star(x) = \sum_{i=1}^P g({v_i^\star}^\top x)$ with orthonormal directions and a link function $g$ whose Hermite expansion starts at degree 2 and has its next non-zero coefficient at degree $L_1 \ge 3$ (Section 2.1). The paper writes the link as a phi and the degree as an L; the wiki reserves both letters, so this note uses $g$ and $L_1$.

> [!notation]
> - $P$ — the number of relevant directions of the target. Here $P$ counts directions, not parameters.
> - $L_1$ — the degree of the next non-zero Hermite coefficient of the link function, $L_1 \ge 3$, written $L$ in the paper. Here it is a degree, not the depth.
> - $v_i^\star$ — the $i$-th ground-truth direction.
> - $g$ — the link function of the target, a Hermite series; the paper's symbol is a phi.

- Trains a two-layer network of width $\tilde O(P)$ in two stages: online spherical SGD on the correlation loss with the output weights fixed at 1, then ridge regression on the output weights on fresh samples (Section 2.2).
- Proves that after stage 1 each ground-truth direction has neurons converged to it, and that the whole procedure reaches mean-squared error $\varepsilon_\star$ with probability $1 - O(\delta)$ using $\tilde{O}(d P^{L-1})$ samples and steps (Theorem 2.1), matching, up to logarithmic terms, the complexity of learning $P$ single-index models with the subspace known in advance, except that the noise scales with $d$.

> [!notation]
> - $\varepsilon_\star$ — the accuracy the statement reaches.
> - $\delta$ — the failure probability of the statement.

- Shows why the lowest order alone is not enough: when the link function's first non-zero Hermite coefficient is at degree 2, rotational invariance makes only the subspace recoverable, and the higher-order terms are what make the individual directions identifiable (Section 1).
- States the limitation: the directions must be orthogonal (or near-orthogonal), the signal strengths isotropic, and the authors conjecture that a hierarchical structure across orders would let online SGD learn the directions sequentially in the general case (Section 5).

## Limits

- The result is for one architecture and algorithm: a two-layer network trained by online spherical SGD on the correlation loss with the output layer fitted afterwards by ridge regression on fresh samples.
- Orthogonality of the target directions is essential to the proof; the paper says the task is hard in general when they are not near-orthogonal.
- The bound is $\tilde O$: it hides polylogarithmic factors in the dimension, the number of directions and the accuracy.
