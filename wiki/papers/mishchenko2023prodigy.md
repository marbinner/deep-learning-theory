---
type: paper
title: "Prodigy: An Expeditiously Adaptive Parameter-Free Learner"
authors: [Konstantin Mishchenko, Aaron Defazio]
year: 2023
arxiv: "2306.06101"
summary: Introduces Prodigy, a modification of D-Adaptation that improves its worst-case convergence rate by a factor of the square root of a logarithm; an arXiv preprint.
review: draft
---

## What it shows

- Introduces [[Prodigy]], a modification of [[D-Adaptation]] whose step size divides by the accumulated squared gradients weighted by the current lower bound, so that the step size can be larger than AdaGrad's (Section 2, Algorithms 1 and 2).
- Proves for the gradient-descent version a bound whose dependence on the initial estimate is a square root of a logarithm, and for the dual-averaging version a rate of order the distance times the gradient bound over the square root of the number of steps, times the square root of the logarithm of the ratio (Theorems 1 and 2).
- Shows that the methods are optimal among algorithms whose iterates stay within an exponentially growing ball, by a matching lower bound (Definition 1 and Theorems 3 and 4).
- Reports experiments on twelve logistic-regression datasets, VGG11 and ResNet-50 on CIFAR-10, ViT on ImageNet, LSTM on IWSLT14, DLRM on Criteo, VarNet on the Knee MRI dataset, and RoBERTa and GPT on BookWiki, where Prodigy outperforms D-Adaptation and comes close to hand-tuned Adam (Section 6).

## Limits

- The convergence theorems are for a convex Lipschitz objective, and the paper states that its theory does not cover the stochastic setting of the deep learning experiments.
- The paper reports that its method still trails tuned Adam on vision transformers, though by less than D-Adaptation does (Section 6.1).
