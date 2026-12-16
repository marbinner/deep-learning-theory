---
type: paper
title: "Looped Transformers are Better at Learning Learning Algorithms"
authors: ["Liu Yang", "Kangwook Lee", "Robert Nowak", "Dimitris Papailiopoulos"]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2311.12424"
summary: Trains input-injected looped transformers with a truncated loss over the last loops on in-context learning tasks, and reports fixed-point solutions beyond the trained loop count.
review: draft
---

## What it shows

- Defines a looped decoder transformer that applies one shared block repeatedly, with input injection `Y_{t+1}=M(Y_t+P)` and a truncated training loss over the last `T` of `b` unrolled loops (Sections 4, 4.1 and 4.2, Eq. (1)).
- Reports that a looped transformer trained with input injection on in-context linear regression approximates a fixed-point solution beyond the loops it was trained on, whereas the weight-tying variant without input injection diverges after the trained loop count (Section 4.1, Figure 3; Section 6).
- Reports that the maximum training loop count `b` and loss window `T` control whether the solution stays stable beyond training: a lower `b` can diverge, a higher `b` locates a robust fixed point, and `b=20`, `T=15` is chosen for linear regression (Section 4.2, Figure 4).
- Reports comparable in-distribution performance to a 12-layer unlooped transformer with about 0.79M against 9.48M parameters, and an inductive bias on out-of-distribution linear regression prompts (Sections 5.2 and 5.4).

## Limits

The fixed-point extrapolation is within the training input distribution: the source says the model has an error floor and fails on out-of-distribution input scaling, so it emulates fixed-point iteration for the trained distribution rather than learning an algorithm that generalizes to arbitrary distributions (Section 6). The optimal `b` and `T` are found by hyperparameter search and vary across tasks. There is no theorem about training convergence or the learned update.
