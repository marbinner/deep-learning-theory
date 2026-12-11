---
type: paper
title: "Task-Robust Model-Agnostic Meta-Learning"
authors: [Liam Collins, Aryan Mokhtari, Sanjay Shakkottai]
year: 2020
venue: Advances in Neural Information Processing Systems 33 (NeurIPS 2020)
arxiv: "2002.04766"
summary: "Reformulates the MAML objective as the worst-case task loss over the meta-training tasks, with convergence rates for its algorithm and a Rademacher bound for new tasks in the tasks' convex hull."
review: draft
---

## What it shows

> [!notation]
> - $\varepsilon$ — the accuracy of the solution the convergence theorems reach.
> - $\delta$ — the slack in the stationarity condition of the nonconvex setting.

- Reformulates meta-training as the min-max problem of minimizing the maximum task loss over the observed tasks (Eq. (2)) and its relaxed form over the probability simplex on the tasks (Eq. (3)).
- Proposes TR-MAML, alternating projected stochastic gradient descent-ascent on the weights and on the task weights, and proves convergence to an $\varepsilon$-accurate point at the optimal rate $O(\varepsilon^{-2})$ in the convex setting (Theorem 1) and to an $(\varepsilon,\delta)$-stationary point at the rate $O(\max\{\varepsilon^{-5}, \delta^{-5}\})$ in the nonconvex one (Theorems 2 and 3).
- Bounds the generalization error of any new task whose distribution is a mixture of the meta-training task distributions (Theorem 4), by a standard Rademacher complexity bound over the pooled task instances.
- Reports on sinusoid regression under a distributional shift between meta-training and meta-testing and on Omniglot classification that the min-max solution improves the worst-case task performance while nearly matching the average performance of MAML (Section 6).

## Limits

The convergence theorems are for the TR-MAML algorithm on its min-max objective, with assumptions on the per-task losses (Assumption 1 and Assumption 2); they are not statements about MAML's objective. The generalization bound is for a new task inside the convex hull of the observed task distributions, and its proof is a standard Rademacher bound with a union bound, which the source states and omits (Appendix I).
