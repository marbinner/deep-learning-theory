---
type: paper
title: "The Ideal Continual Learner: An Agent That Never Forgets"
authors: ["Liangzu Peng", "Paris V. Giampouras", "René Vidal"]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023"
arxiv: "2305.00316"
summary: Defines the Ideal Continual Learner as sequential minimization over the intersection of earlier minimizer sets, unifies continual learning methods, and proves generalization bounds for an exact and a rehearsed version.
review: draft
---

## What it shows

- **Shared multitask model.** All tasks' objective minimizer sets have a nonempty intersection (Assumption 1 for empirical minimizers; Assumption 2 for population minimizers). The Ideal Continual Learner recursively restricts the parameter set to the minimizers of each new task inside the previous intersection, so it solves every earlier task optimally (Definition 1 and Proposition 1).
- **Equivalence with multitask learning and stored information.** Under the shared-minimizer condition, the ideal learner's feasible set at step $t$ equals the common minimizers of all tasks so far (Proposition 1), equivalently the minimizers of the multitask objective (Proposition 4); storing all data and losses recovers it (Remark 1), and storing all gradient equations recovers it when the objectives are convex and differentiable and the hypothesis space is $\mathbb{R}^n$ (Proposition 3 and Remark 2).
- **Generalization of the ideal learner.** Under the empirical shared-minimizer condition (Assumption 1) and uniform convergence of each task's empirical loss, with bounded parameter norm and an $M$-Lipschitz loss (Assumption 3), the ideal learner's empirical minimizer has population loss at most the task optimum plus a uniform-convergence term $\zeta(N_t, \delta/T)$ (Theorem 1 and Definition of $\zeta$ in Eq. (14)).
- **Rehearsal bound.** If $s_t$ samples are stored from each earlier task and the model is retrained on task $T$ together with all stored samples, then under the population shared-minimizer and uniform-convergence conditions, every global minimizer of the rehearsal objective has total population loss over all $T$ tasks at most the sum of the per-task optima plus $\zeta(N_T,\delta/T) + \sum_{t=1}^{T-1}\zeta(s_t,\delta/T)$ (Theorem 3, Eq. (19)). Larger stored sample counts $s_t$ make the added term smaller, and the bound is unchanged by which $s_t$ samples are stored (Section 4.4).

## Limits

- The bound assumes a common global minimizer for all task populations and a uniform-convergence condition requiring the parameter dimension $n$ to be small compared with the per-task sample sizes; it is a generalization bound for the rehearsal objective, not a lower bound on the memory required (Assumptions 2–3 and Theorem 3).
- The error term grows with the number of tasks through the failure probability split $\delta/T$; the source notes that an exponentially large $T$ makes the term large unless $m_t$ grows (Section 4.1 and Theorem 1).
- Rehearsal retrains on the current task and stored samples jointly; the paper does not analyze sequential gradient descent interference, feature drift, or tasks whose shared latent subspace rotates (Section 4.4).
- The theorem bounds the sum of population losses over tasks, not each task separately, and it does not specify the minimum number of stored examples needed to achieve a given error.

> [!notation]
> - $T$ — the number of tasks.
> - $N_t$ — the number of samples from task $t$; the source writes `m_t`.
> - $s_t$ — the number of stored examples from earlier task $t$.
> - $M$ — a Lipschitz constant in the source's Assumption 3.
> - $\zeta(N,\delta)$ — the uniform-convergence error bound at sample size $N$ and failure probability $\delta$.
> - $\delta$ — the failure probability.
