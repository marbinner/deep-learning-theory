---
type: paper
title: "Towards Resolving the Implicit Bias of Gradient Descent for Matrix Factorization: Greedy Low-Rank Learning"
authors: [Zhiyuan Li, Yuping Luo, Kaifeng Lyu]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2012.09839"
summary: Shows that gradient flow with infinitesimal initialization on a symmetric matrix factorization follows a greedy rank-increasing algorithm, refutes the minimum nuclear norm conjecture, and explains the benefit of depth.
review: draft
---

## What it shows

- Theorems 5.6 and 5.8: for a convex loss with a unique top eigenvalue of $-\nabla f(0)$, gradient flow from an initialization converging to zero with positive alignment starts along the top eigenvector direction and, when the rank-1 critical point it approaches is a minimizer, converges to it; the trajectory in each phase matches that of Greedy Low-Rank Learning (GLRL), the algorithm that optimizes under a rank constraint and raises the constraint by one whenever it fails.
- Example 5.9: a 4-by-4 matrix completion problem in which every rank-1 stationary point attains the global minimum and none minimizes the nuclear norm, so gradient flow with infinitesimal initialization converges to a solution that is not of minimum nuclear norm: a counterexample to the conjecture of [[gunasekar2017implicit]].
- Theorem 6.2 and Theorem 6.4: for depth $L \ge 3$ with balanced identity initialization, the trajectory stays $O(\alpha^{1/(P(P+1))})$ close to deep GLRL at fixed times, and when the rank-1 minimizer exists the trajectory comes within $O(\alpha)$ of it at some time (the infimum over times), versus a $1$-low-rankness of $\Omega(\alpha^{1-\mu_2/\mu_1})$ intuitively for depth 2: depth makes the low-rank phase effective at larger initialization scales (Section 6).
- Theorem G.5: for a differential equation with a smooth right side whose solutions exist for all times, the starts that converge to an unstable critical point have measure zero.
- Experiments (Figures 1, 2, 5): for depth 2 the gradient flow trajectory converges to that of GLRL (Figure 1); GD passes by the critical points of GLRL as the initialization shrinks and gets closer to them for $L \ge 3$ (Figure 2); depth $L \ge 3$ reaches smaller low-rankness than depth 2 at practical initialization scales (Figures 2, 5).

> [!notation]
> - $\alpha$ — the scale of the initialization: the factors start at $\alpha$ times the identity.
> - $P$ — half the depth, $P = L/2$; the source uses it to index the phases of deep GLRL.
> - $\mu_1$ — the largest eigenvalue of the negative gradient of the loss at the origin.
> - $\mu_2$ — the second largest eigenvalue of the negative gradient of the loss at the origin.

## Limits

The equivalence of gradient flow and GLRL is proved under regularity conditions (unique top eigenvalues, local analyticity, boundedness in the first phase) that the paper expects to hold generically but leaves to future work to justify. The deep result is for identity initialization, a convex loss on symmetric matrices, and a minimizer in the positive semidefinite matrices of rank at most $1$. The paper's own conclusion says the counterpart of GLRL for deep neural nets is future work.