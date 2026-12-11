---
type: paper
title: "Trust Region Policy Optimization (ICML 2015)"
authors: [John Schulman, Sergey Levine, Philipp Moritz, Michael I. Jordan, Pieter Abbeel]
year: 2015
venue: "Proceedings of the 32nd International Conference on Machine Learning (ICML 2015), PMLR 37:1889-1897"
arxiv: "1502.05477"
summary: "Introduces trust region policy optimization: a policy-iteration procedure that maximizes a surrogate objective subject to a bound on the average KL divergence between successive policies, solved by conjugate gradients and a line search."
review: draft
---

## What it shows

> [!notation]
> - $\alpha$ — the bound on the distance between the new and the old policy in the improvement guarantee, the maximum total-variation divergence of Equation 7.
> - $\gamma$ — the discount factor of the return.
> - $C$ — the penalty coefficient of the improvement guarantee, $4\gamma\varepsilon/(1-\gamma)^2$.
> - $\delta$ — the bound on the KL divergence between the new and the old policy, the size of the trust region.
> - $\varepsilon$ — the largest absolute advantage over states and actions, the constant of the improvement guarantee.

- Proves that an update within a bound $\alpha$ on the maximum total-variation divergence between the new and the old policy improves the expected discounted return by at least the improvement of a local surrogate objective, less a penalty of order $\alpha^2$ scaled by $4\gamma/(1-\gamma)^2$ and the largest absolute advantage (Theorem 1, Equation 8); since the square of the total-variation divergence is at most the KL divergence, the same bound holds with the maximum KL divergence in its place (Equation 9).
- Derives a practical algorithm from this bound: maximize the surrogate objective subject to a bound $\delta$ on the *average* KL divergence between the new and the old policy, in place of a penalty with the coefficient the theory recommends, which would make the steps prohibitively small (Sections 4 and 5, Equations 11 to 13).
- Solves the constrained problem approximately by a search direction from a linear approximation to the objective and a quadratic approximation to the constraint — a conjugate-gradient solve with the Fisher information matrix, computed analytically as the Hessian of the KL divergence rather than as the covariance of the gradients — followed by a backtracking line search that keeps the constraint satisfied (Section 6, Appendix C).
- Gives two sampling schemes for the objective and the constraint: *single path*, which samples trajectories as in a policy gradient, and *vine*, which rolls out several actions from a chosen set of states with common random numbers, at lower variance but at the cost of many more calls to the simulator and of requiring state resets (Section 5).
- Reports that the same algorithm learns simulated robotic swimming, hopping and walking gaits in MuJoCo from general-purpose policies and simple rewards (Section 8.1), and plays seven Atari games from raw images with a convolutional policy of 33,500 parameters (Section 8.2, Table 1); constraining the KL divergence works more robustly than a fixed penalty coefficient, and the average-divergence constraint performs similarly to the maximum one of the theory (Sections 8.1 and 9).

The title above is the arXiv record's, with the venue added to set it apart from the wiki's catalogue entry of the same name, which the linter will not let two notes share; the ICML proceedings page lists the paper as "Trust Region Policy Optimization".

## Limits

The monotonic-improvement guarantee is proved for the exact objective and constraint with exact advantage values; the practical algorithm replaces the bound on the maximum KL divergence with the average one, uses a fixed $\delta$ instead of the theoretical penalty coefficient, and ignores the estimation error of the advantage function (Sections 4, 6 and 9). The experiments are on simulated robotic locomotion and on Atari games from images, and the max-KL variant of the constraint was tractable only on cart-pole (Section 8.1).
