---
type: paper
title: "Uniform-in-Time Weak Error Analysis for Stochastic Gradient Descent Algorithms via Diffusion Approximation"
authors: [Yuanyuan Feng, Tingran Gao, Lei Li, Jian-Guo Liu, Yulong Lu]
year: 2020
venue: "Communications in Mathematical Sciences 18(1), 163-188 (2020)"
arxiv: "1902.00635"
summary: Extends the weak error analysis of the diffusion approximation of constant-step-size SGD from finite to infinite time near a local minimum around which the random losses are locally strongly convex.
review: draft
---

## What it shows

- Under local strong convexity of each random loss in a ball around a local minimum, with uniformly bounded random gradients at the minimum and a ball radius larger than `16b/(3\gamma)`, the SGD iterates stay in the ball for all time with a sufficiently small constant step size (Assumption 1 and Lemma 1, Section 2).
- A truncated formal series expansion of the solution of the backward Kolmogorov equation of the second-order stochastic modified equation approximates the distributions of the iterates with weak error $O(\eta^2)$ uniformly in the number of steps, for test functions supported in the ball (Theorems 1 and 2, Sections 2.1 and 2.2).
- The paper notes that the diffusion approximation cannot be uniform in time for globally nonconvex objectives with several locally strongly convex minima, and that its local information is enough to capture the long-time behavior near one minimum (Remark 1, Section 2.2).
- Corollary 2 derives a weak expansion of the stationary distribution of the iterates and shows that SGD reaches an $O(\eta)$ neighborhood of the minimum in $O(\eta^{-1}\log(\eta^{-1}))$ steps (Section 2.2).

## Limits

- The approximation is of a truncated formal power series `u_0+\eta u_1`, not of the exact solution of the modified stochastic differential equation, and it is proved only inside a ball on which every random loss is strongly convex (Assumption 1 and Theorem 2).
- The theorem assumes a uniform bound on the random gradients at the minimum, unbiased random gradients, and a radius satisfying the confinement inequality of Assumption 1; it does not cover crossing a saddle out of the ball.
- The published version is in Communications in Mathematical Sciences 18(1), 163-188 (2020), verified against Crossref (DOI 10.4310/cms.2020.v18.n1.a7); the statements and quotations here were read from the arXiv preprint.
