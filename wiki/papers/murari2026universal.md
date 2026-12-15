---
type: paper
title: "Universal Approximation by 1-Lipschitz Networks: The Vector-Valued Case"
authors: ["Davide Murari", "Takashi Furuya", "Carola-Bibiane Schönlieb"]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.03560"
summary: Gives four structural conditions under which a family of 1-Lipschitz maps is dense in the vector-valued 1-Lipschitz class, proves universality for four architectures and for spectrally constrained ReLU networks, with width and depth bounds.
review: draft
---

> [!notation]
> - $R_\mathrm{dom}$ — the radius of the ball that contains the compact domain of the target in Theorem 5.1; the source writes it with the capital letter R.
> - $B_\infty$ — the bound on the norm of the values of the target on its domain in Theorem 5.1; the source writes it with the capital letter B.
> - $\rho$ — the radius of the cover of the domain: the covering argument of the construction approximates the target on a $\rho$-net of the domain.
> - $C(R_\mathrm{dom}, B_\infty)$ — a constant that depends only on the radius of the domain and the bound on the values of the target.
> - $c$ — the output dimension of the networks of Theorem 5.1; the source writes it with the lower-case letter $m$, and the input dimension with $n$.

## What it shows

- An abstract universality theorem: a family of 1-Lipschitz maps that contains the affine nonexpansive maps, represents the scalar absolute value, is closed under composition and realises parallel compositions on compact sets is dense in the class of vector-valued 1-Lipschitz functions on every compact set (Theorem 3.1, under assumptions (A1)–(A4)). The proof reduces universality to interpolation of finite 1-Lipschitz-compatible datasets and represents the interpolant through the reflected proximal map of a convex piecewise-affine function, via an explicit Kirszbraun extension theorem (Sections 2 and 3). The statement is [[A family of nonexpansive maps with the four structural properties is a universal approximator of vector-valued Lipschitz functions]].
- Universality of concrete architectures: nonexpansive residual networks, GroupSort networks, deep spline networks and absolute-value networks satisfy the four conditions (Corollary 4.1), and spectrally constrained ReLU networks — affine layers with spectral norm at most one and the rectified linear activation — satisfy a weaker version in which the absolute value is approximated rather than represented (Corollary 4.2). The statements are [[Nonexpansive residual, GroupSort, spline and absolute-value networks approximate every vector-valued Lipschitz function]] and [[Spectrally constrained ReLU networks approximate every vector-valued Lipschitz function]].
- Quantitative bounds: for a 1-Lipschitz target on a compact set of radius $R_\mathrm{dom}$ with values bounded by $B_\infty$, in each of the four architectures there are networks of width of order $L(n+c) + (1+2R_\mathrm{dom}/\rho)^n$ and depth of order $L$ with uniform error at most $2\rho + C(R_\mathrm{dom},B_\infty)(1+2R_\mathrm{dom}/\rho)^{n/2}/\sqrt{L}$, where $n$ is the input dimension, $c$ the output dimension and the cover radius $\rho$ trades the two terms (Theorem 5.1). The statement is [[A nonexpansive network approximates a vector-valued Lipschitz target with error at most two radii plus a term over the square root of the depth]].

## Limits

- The quantitative theorem covers the four architectures with exact absolute-value representation; spectrally constrained ReLU networks are excluded from it, because approximating the absolute value adds an error that the complexity bounds must account for (after Corollary 4.2).
- The width bound is exponential in the input dimension through the covering number $(1+2R_\mathrm{dom}/\rho)^n$; the paper says it does not aim at optimally-sized networks and leaves more efficient interpolation sets to future work (Section 5).
- The results are for the 1-Lipschitz class on compact sets: no smoothness beyond the Lipschitz bound is assumed or exploited, so no rate better than the Lipschitz rate is proved, and nothing is said about compositional structure of the target.
- The paper is a preprint; its bounds are existence statements about the best network of each architecture, with no claim about training.