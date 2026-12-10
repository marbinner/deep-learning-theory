---
type: paper
title: "Neural Networks Learn Generic Multi-Index Models Near Information-Theoretic Limit"
authors: [Bohan Zhang, Zihao Wang, Hengyu Fu, Jason D. Lee]
year: 2026
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2511.15120"
summary: Proves that layer-wise gradient descent on a two-layer network learns a generic polynomial multi-index model up to vanishing test error with a near-linear sample size and quadratic time.
review: draft
---

## What it shows

- Studies the Gaussian multi-index model $f^\star(x) = g(Ux)$ with $U \in \mathbb{R}^{r\times d}$ of orthonormal rows, a polynomial link $g$ of degree $p_1$ and constants $r, p_1$, over standard Gaussian inputs (Section 2, Assumption 1). The paper writes the link as $g^\star$ and the index matrix as $U$; this note keeps the wiki's $g$ and $U$.

> [!notation]
> - $U$ — the matrix whose rows are the $r$ orthonormal index directions of the target.
> - $g$ — the link function of the multi-index target.
> - $r$ — the number of index directions of the target.
> - $p_1$ — the degree of the polynomial link function. Here $p_1$ is a degree, not the number of parameters.
> - $T$ — the number of training steps of the layer-wise algorithm; $T_1$ and $T_2$ count the steps of its two stages.
> - $\kappa$ — the condition number of the second-order matrix of the loss at the target.
> - $D$ — a constant in the failure probability of the theorem.

- Proves that a two-layer network trained by layer-wise gradient descent — the first layer for $T_1$ steps, then the output layer on a second dataset — reaches population loss $o_d(1)$ with probability $1-O(d^{-D/2})$, a width $m=d^{o_d(1)}$ and a sample size $n=\tilde\Theta(d)$, in total time $\tilde\Theta(d^2)$, when the loss is convex and the second-order matrix of the loss at the target has rank $r$ (Theorem 1 and Corollary 3.1).

- Shows that the optimal first-stage time is $T_1=\lceil\sqrt{\log d/\log\kappa}\rceil$: too few steps leave finite-sample noise in the features, too many collapse them onto the leading direction (Section 4, Section 4.2).

- Reports simulations: with $r=2$ and $d$ growing, the smallest sample-size exponent needed for a test error below a threshold tends to one, and on a target of two degree-4 Hermite polynomials the choice of loss decides whether the directions are recovered (Section 6).

## Limits

- The target is a polynomial of constant degree in a constant number of directions over standard Gaussian inputs; the link's degree and the number of directions do not grow with $d$.
- The guarantee needs a generic non-degeneracy condition on the second-order information of the loss at the target (Assumption 5), which the authors state is the central assumption and is not guaranteed for every target-loss pair; they report a target for which the square loss is degenerate and the Huber loss is not (Section 6.2).
- The network is trained layer by layer with sample splitting, not jointly, and the first layer needs a number of steps that grows as $\sqrt{\log d}$; the authors believe that a network trained jointly would adaptively find the optimal stopping time, but they do not prove it (Section 4.2). Targets with a generative-staircase structure are outside the analysis, and the paper says it is not clear whether or how to extend the result to them (Section 1.1 and Section 5), while it conjectures that the result extends to non-Gaussian inputs with finite second moments and an incoherence condition (Section 7).
- The corollary is asymptotic in $d$: its $\tilde\Theta$ hides the $d^{o_d(1)}$ factors, and the width and sample size that give the $o_d(1)$ risk depend on the degree, the monomial exponent and the condition number only through such factors; Theorem 1 itself gives an explicit risk bound for every $d$ with $n, m \lesssim d^{D/4}$.
