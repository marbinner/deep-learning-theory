---
type: paper
title: "On the Variance of the Adaptive Learning Rate and Beyond"
authors: [Liyuan Liu, Haoming Jiang, Pengcheng He, Weizhu Chen, Xiaodong Liu, Jianfeng Gao, Jiawei Han]
year: 2020
venue: International Conference on Learning Representations (ICLR)
arxiv: "1908.03265"
summary: Identifies the large variance of the adaptive learning rate in the early stage of training as the problem warmup fixes, and introduces Rectified Adam (RAdam), which multiplies the Adam step by a factor that rectifies that variance.
review: draft
---

## What it shows

- The adaptive learning rate of Adam has a problematically large variance in the early stage of training, because too few samples have been used; warmup works as a variance reduction technique (Sections 2–3, with simulations in Section 5.3).
- Introduces [[RAdam]], a variant of Adam that multiplies the step by a rectification factor built from the estimated degrees of freedom of the second-moment average (Algorithm 2), which reaches performance similar to Adam with heuristic warmup without a warmup hyperparameter (Sections 4 and 5).
- In the first updates, while those degrees of freedom are at most 4, the variance of the adaptive learning rate is intractable and RAdam takes plain momentum steps instead.

## Limits

The variance analysis assumes the exponential moving average of squared gradients is distributed as a scaled inverse chi-square with a number of degrees of freedom estimated at each step, an approximation the paper checks only by simulation (Section 5.3); the rectification term is a first-order approximation of the variance ratio. The improvements over Adam are empirical, on LSTM language modeling, CIFAR-10, ImageNet and neural machine translation, with no convergence guarantee.
