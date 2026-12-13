---
type: paper
title: "Residence and Escape in Stochastic AdamW"
authors: ["Bangjie Wang", "Ning Ning"]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.09576"
summary: Stochastic AdamW resides near a stable equilibrium with polynomial failure probability under a moment bound on the sampled gradient, converges under summable step powers, and escapes a two-well objective in exponential mean time.
review: draft
---

## What it shows

- **Local residence with a polynomial failure probability** (Theorem 1, Section 3.1): conditional on the full state — position and both moment estimates — entering a ball around a locally asymptotically stable equilibrium of the AdamW state field at a late step, the probability that it leaves a larger ball over an accumulated-time horizon $H \ge 1$ is at most a constant times the horizon times the step size to the power $p-1$, where the exponent comes from a moment bound of order $2p$ on the sampled gradient with $p$ between one and two, and the constant depends neither on the entry step nor on the horizon. Constant step sizes are allowed.
- **Convergence under summable step powers** (Theorem 1(b) and 2(c)–(d), Sections 3.1–3.2): with memory rates converging and the sum of the step powers tending to zero, the probability that the iterates fail to converge is at most a constant times the tail of that sum conditional on entry; unconditionally, the failure probability is at most a constant times the whole sum, to an equilibrium of the selected decay and uniformly in the weight decay under nondegeneracy (Theorem 2(c)), or to the selected equilibrium when it is locally asymptotically stable, with a constant that may depend on the decay (Theorem 2(d)).
- **Global entry and equilibrium selection** (Theorem 2, Section 3.2): under global regularity, coercivity, isolated critical points whose Hessian kernel has dimension at most one and a relation between the two memory rates, the continuous limit dynamics selects an equilibrium for every sufficiently small fixed positive decay, and from zero-initialized moments the stochastic iterates reach its neighborhood with failure probability of order the step size to the power $(p-1)/2$ over a logarithmic window.
- **The exponent $p-1$ is sharp** (Example 1, Section 4.1): for every moment exponent in $(1,2]$ there is a symmetric noise law with finite moment of twice that order and the scalar quadratic objective for which full-state residence fails with probability tending to one on windows whose length is the step size to a power above $p-1$; the mechanism is a rare large gradient sample knocking the second-moment estimate out while the position stays near equilibrium.
- **Exponential residence under bounded gradients** (Theorem 3, Section 4.2): if the sampled gradients are almost surely bounded on the neighborhood, the conditional failure probability over any horizon $H \ge 1$ decays exponentially in the inverse step size, up to a factor linear in the horizon.
- **Eventual escape from a well with exponential mean time** (Example 2 and Corollary 4, Section 4.3): in a two-well scalar model with a two-point gradient oracle, for each fixed sufficiently small positive decay and every sufficiently small step size, the iterates enter the lower-loss region almost surely and the position never converges for any step size between zero and one; the mean accumulated hitting time is between two exponentials of the inverse step size.
- **Weight decay shifts the equilibrium** (Corollary 27, Appendix I, and the experiments of Section 4.5): the equilibrium of AdamW moves away from a critical point of the loss at small decay, the shift depends on the sampling variance, and experiments on regression and language-model adaptation show persistent parameter fluctuations under constant steps, second-moment sensitivity to noise tails, and sampling-dependent decay bias.

## Limits

- The residence and convergence results concern the full state (position and both moment estimates), not the loss alone, and the local results are conditional on entry; entry from zero-initialized moments needs the extra global assumptions of Theorem 2, whose logarithmic-window bound carries the weaker exponent.
- The moment bound is of order exactly twice the moment exponent, which lies in $(1,2]$: gradients may be unbounded but noise with no finite second moment is excluded, so the heavy-tailed case is outside the theorems (Section 3.1, after Assumption 1).
- The two-well escape result is for a scalar model with a two-point oracle and small fixed decay, not for trained networks; the experiments in Section 4.5 are illustrations, not theorems.
- Example 1 leaves the boundary case open, and the escape analysis needs weight decay bounded away from zero and sufficiently small; the paper states no result for zero decay escape.
- The paper is a preprint (72 pages, 8 figures, no journal reference at the time of writing); its proofs were not re-derived here.