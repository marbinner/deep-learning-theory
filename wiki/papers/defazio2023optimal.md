---
type: paper
title: "Optimal Linear Decay Learning Rate Schedules and Further Refinements"
authors: [Aaron Defazio, Ashok Cutkosky, Harsh Mehta, Konstantin Mishchenko]
year: 2023
venue: "arXiv preprint"
arxiv: "2310.07831"
summary: Derives the linear decay schedule as the worst-case optimal one for SGD, refines it from the observed gradient norms, and reports that warmup followed by linear decay is the best overall non-adaptive schedule in its comparison.
review: draft
---

## What it shows

- In its worst-case analysis of stochastic gradient descent, the optimal learning rate schedule is the linear decay, with the rate proportional to one minus the fraction of the run completed; Corollary 2 gives the rate that attains the bound (Section 2, Corollary 2).
- The refined schedules, built from the observed gradient norms, exhibit a warmup and a rapid decay to zero near the end of training (Section 1, Figure 1; Section 3).
- Among non-adaptive schedules, warmup followed by linear decay is the best overall in its comparison and outperforms cosine decay (Section 1); linear decay matches or outperforms the cosine schedule on all of its problems except ViT (Section 3.3), and on its language-model ablations it performs better than cosine decay across all model sizes (Section 3.5).

## Limits

The optimality is a worst-case bound under the assumptions of the paper's Theorem 1, and the paper says that its theory is limited to the convex setting (Appendix A); the experiments compare schedules on the benchmarks the paper lists, and the refinement process produced degenerate schedules that fail on the CIFAR problems when its assumptions break down (Section 3.3, Appendix A).
