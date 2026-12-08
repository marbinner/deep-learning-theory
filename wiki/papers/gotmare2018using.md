---
type: paper
title: "Using Mode Connectivity for Loss Landscape Analysis"
authors: [Akhilesh Gotmare, Nitish Shirish Keskar, Caiming Xiong, Richard Socher]
year: 2018
venue: "ICML 2018 Workshop on Modern Trends in Nonconvex Optimization for Machine Learning"
arxiv: "1806.06977"
summary: Finds high-accuracy mode-connecting curves between networks trained with different batch sizes, optimizers, learning-rate schedules, weight decay, initialization and data augmentation.
review: draft
---

## What it shows

- Tests whether the mode-connecting procedure of Garipov et al. works when the two endpoints are trained differently. The reference model is a VGG-16 on CIFAR-10 trained with SGD, and six variants differ from it in one respect each: a batch size of 4000 instead of 100, the Adam optimizer, a linearly decaying learning rate, a weight decay of $5 \times 10^{-6}$ instead of $5 \times 10^{-4}$, a larger initialization variance, and no data augmentation (Section 3).
- A high-accuracy curve is found for each of the six pairs within a few epochs of curve training; validation accuracy along each curve is close to that of the two endpoints (Section 3 and Figure 1).
- Uses the curves to study SGD with warm restarts: the iterates move over training-loss barriers between restarts, but the authors do not find support for the claim that SGDR converges to and escapes from several local minima (Sections 4 and 5).

## Limits

This is a workshop paper with one architecture and one dataset for the resilience experiments. The curves are found with the procedure of Garipov et al. and the evidence is validation accuracy, not a theorem. The analysis of warm restarts is a study of one training run.
