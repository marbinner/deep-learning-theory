---
type: paper
title: "Multitask Interactions in Recurrent Dynamics across 100 Cognitive Tasks"
authors: ["Sílvia García-Hernández", "Leema Hamid", "Manuel Brenner"]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.33926"
summary: Trains a hierarchical almost-linear RNN jointly on 100 cognitive tasks, relates three learned task-similarity spaces to pairwise transfer and leave-one-out adaptation, and reports negative transfer and joint capacity costs.
review: draft
---

## What it shows

- Trains a hierarchical almost-linear recurrent network jointly on 100 cognitive tasks and defines three pairwise task-similarity spaces from hierarchical task features, linear-region usage and recurrent-state geometry (Sections 3 and 4.3).
- Reports that combining individually linearly solvable tasks requires more nonlinear units as the number of jointly trained tasks grows, and that individual tasks can be simple while their joint implementation requires additional complexity (Section 4.2, "Individual vs. joint solvability"; Section 5).
- Evaluates pairwise transfer between all ordered pairs of individually trained task models and reports that pretraining improves early learning relative to random initialization in about 70% of source-target pairs, while for some targets training from scratch beats most pretrained sources, so pairwise transfer can be negative (Section 4.4, "Task isolation predicts individual-model transfer"; Appendix A.2).
- Reports modest negative Spearman correlations between a task's isolation in the joint model's geometry or region-use spaces and its source quality for pairwise transfer (minus 0.26 and minus 0.23), and stronger negative correlations when fine-tuning from another task's feature vector (minus 0.74, minus 0.86 and minus 0.53 in the three spaces) (Section 4.4; Appendix A.2).
- Reports leave-one-out adaptation of a model pretrained on 99 tasks to the held-out task: initializing the task feature from the best source vector reaches 92.1% accuracy with a standard error of 0.1 percentage points, close to the fully trained joint model's 96% and slightly above individually trained models (about 91%), while mean-feature initialization reaches only 84.5% with a standard error of 1.9 percentage points (Section 4.4, "Leave-one-out adaptation").

## Limits

- The study is empirical and tied to one battery of 100 cognitive tasks, one recurrent model family and training setup; the source states that the field lacks standardized benchmarks and that the conclusions may depend on architecture and optimization (Section 5).
- It measures pairwise transfer and joint or leave-one-out adaptation, not the effect of task order on a sequential learner; no sequential task-order experiment is reported.
- The best-source initialization is described by the authors as an oracle upper bound, not a realistic adaptation strategy (Section 4.4).
