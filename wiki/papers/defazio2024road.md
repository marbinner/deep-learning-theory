---
type: paper
title: "The Road Less Scheduled"
authors: [Aaron Defazio, Xingyu Alice Yang, Harsh Mehta, Konstantin Mishchenko, Ahmed Khaled, Ashok Cutkosky]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2405.15682"
doi: 10.52202/079017-0320
summary: Introduces schedule-free learning, which replaces a learning-rate schedule by an average of the iterates, with gradients evaluated at a point interpolated between the base sequence and that average.
review: draft
---

## What it shows

- Defines Schedule-Free SGD, the procedure of [[Schedule-free optimization]]: three sequences, a base sequence on which the gradient step is taken, a gradient-location sequence interpolated between the base sequence and a running average of it, and an evaluation sequence that is an equal-weighted average of the base sequence and is the model returned. The momentum parameter interpolates between Polyak–Ruppert averaging at one end and primal averaging at the other (Section 2, Equations 3–5).
- Theorem 1: for a convex objective whose draws are independent and identically distributed and whose loss is Lipschitz in the parameters, with the step size set by the distance of the start from a minimizer, the Lipschitz constant and the square root of the number of steps, the expected excess loss of the average after that many steps is at most that distance times the Lipschitz constant over the square root of the number of steps, for every value of the momentum parameter in the unit interval, so the momentum costs nothing in the worst case.
- Theorem 2: a general online-to-batch conversion for a convex objective, from a base sequence, weights and interpolation weights in the unit interval that are independent of the noise from the current step on, which recovers Polyak–Ruppert averaging, primal averaging and the linear-decay schedule as special cases.
- Theorem 3: if the step size is the large one given by the distance of the start from a reference point over the largest gradient norm, and the base sequence satisfies an online regret condition that the paper reports holding for every problem in its deep-learning experiments (Section 4.1), the average regret is of order the distance over the number of steps times the square root of the summed squared gradient norms.
- Theorem 4 (Appendix B): the equivalent momentum form, in which the change of the gradient location is a momentum term plus a fraction of the base update; at the upper end of the momentum parameter, when the weights are equal, it is Polyak momentum with a time-varying factor, at the lower end plain stochastic gradient descent.
- Theorem 5 and Corollaries 1 and 2 (Appendices C and D) tighten Theorem 2 to an equality with Bregman divergences and give accelerated rates for schedule-free optimistic methods; Theorem 6 (Appendix E) gives a faster rate for a strongly convex objective.
- Experiments on 28 problems, from logistic regression to ImageNet, GPT-2 and the MLCommons AlgoPerf benchmark; the authors report that Schedule-Free SGD and Schedule-Free AdamW match or beat tuned cosine and linear-decay schedules, and that Schedule-Free AdamW is the core algorithm of their winning entry to the AlgoPerf 2024 self-tuning track.

## Limits

- The convergence theory is for convex objectives, with Lipschitz, smooth or strongly convex assumptions as each result states; the authors write that further theory is needed to understand the method (Section 6).
- The large step sizes that perform best in practice are not covered by the worst-case rates except under the condition of Theorem 3, which the paper checks empirically in its own problems and describes as not fully understood for stochastic problems (Section 2.2).
- The best learning rate and weight decay differ from those of the schedule-based baseline, so both have to be swept (Section 6), and a learning-rate warmup is still needed (Section 4.4).
- With batch normalization, the running statistics have to be recomputed on the averaged sequence before evaluation (Section 4.4).
- The evidence in deep networks is empirical: the paper reports losses and accuracies on its benchmarks, not a theorem about them.
