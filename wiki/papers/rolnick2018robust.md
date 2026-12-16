---
type: paper
title: "Deep Learning is Robust to Massive Label Noise"
authors: ["David Rolnick", "Andreas Veit", "Serge Belongie", "Nir Shavit"]
year: 2017
venue: "arXiv preprint"
arxiv: "1705.10694"
summary: Dilutes training sets of MNIST, CIFAR-10 and ImageNet with random labels — up to 100 noisy per clean on MNIST, 10 on CIFAR-10, 5 on ImageNet — and shows that networks still generalize while the clean data needed grows.
review: draft
---

## What it shows

> [!notation]
> - $\alpha$ — the ratio of noisy labels to clean labels in a diluted training set; the source writes it `$\alpha$`.
> - $\delta$ — the skew of the structured noise of Section 3.2: $\delta = 0$ is uniform noise and $\delta = 1$ makes the most common false label as likely as the correct one.

- Section 3, Figures 1-3: training with uniform label noise still gives standard architectures good test accuracy at high ratios: above $90\%$ on MNIST at $\alpha = 100$ (the ConvNet of Figure 1 attains $91\%$ there), above $85\%$ on CIFAR-10 with a ResNet at $\alpha = 10$, above $70\%$ top-5 on ImageNet with a ResNet-18 at $\alpha = 5$. Larger architectures tend also to be more robust to label noise (Figures 1-2).
- Section 3.2: structured noise, biased towards confused, hardly confused or random classes, costs about the same as uniform noise while the correct label remains the most likely; bias towards random classes hurts a little more than bias towards confused classes, and at $\delta \approx 1$, where the most common false label is as likely as the correct one, performance departs from uniform noise.
- Section 3.3: noise drawn from a different dataset (CIFAR-100 images with CIFAR-10 labels) costs about half the drop of same-dataset noise; white-noise images cost nothing measurable.
- Section 4, Figures 8-9: the results indicate there seems to be a critical number of clean training labels below which training does not succeed, and it rises with the noise level; the amount of clean data required grows "slightly faster than linear" in the ratio of noisy to clean examples.
- Section 5: larger batch sizes and lower learning rates mitigate the noise, and the infinite-batch limit is the noisy loss function $H_\alpha$ of equation (3); the source's observations indicate that noisy labels reduce the effective batch size, and it offers as one possible explanation that noisy gradients roughly cancel and only the signal of the clean labels remains.

## Limits

- The noise is non-adversarial: the authors assume unreliable labels come from a stochastic process and say adversarial noise behaves differently (Section 3).
- The analysis of Section 5 is qualitative: the effective-batch-size account is an explanation supported by the batch-size and learning-rate experiments, not a theorem.
- The architectures are convolutional networks and ResNets on three image benchmarks; the paper does not study transformers or text, and its conclusion is about non-adversarial noise.
