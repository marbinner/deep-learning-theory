---
type: paper
title: "How Much Data Are Augmentations Worth? An Investigation into Scaling Laws, Invariance, and Implicit Regularization"
authors: ["Jonas Geiping", "Micah Goldblum", "Gowthami Somepalli", "Ravid Shwartz-Ziv", "Tom Goldstein", "Andrew Gordon Wilson"]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2210.06441"
summary: Measures augmentation value in fitted effective extra samples, compares augmentation with invariant architectures and out-of-distribution tests, and links random augmentation to late-training gradient noise and flatter minima.
review: draft
---

## What it shows

- The exchange rate of an augmentation policy is the number of extra real samples a reference (un-augmented) model would need to match its accuracy, computed from power-law fits to validation accuracy versus base-sample count (Eq. (1)); on CINIC-10 with ResNet-18, TrivialAug (diverse, inconsistent) generates about 100,000 effective extra samples at 50,000 base samples but falls off faster than horizontal flips, which stay beneficial up to 350,000 base samples (Section 3.1, Figure 1).
- Replacing each sample with a single TrivialAug view hurts performance while duplication and quadruplication still help: the policy is inconsistent with the data distribution even though it is diverse (Section 3.1.1, Figure 2).
- On out-of-distribution evaluation, diverse and inconsistent augmentations are worth more than any number of additional in-domain samples on CIFAR-10-C, and quickly match far more in-domain samples on CIFAR-10 validation; for CIFAR-10-C even a single fixed augmentation repetition beats adding almost any number of in-domain samples (Section 3.2, Figures 4–5).
- Three flip-invariant architectures built without augmentation (prediction averaging, orbit selection, E2CNN) outperform un-augmented models at small scale but are caught by models trained with random augmentations as base samples grow, so augmentation's benefit is not only invariance (Section 4.1, Figure 6).
- On a synthetic rotated-CIFAR task where flips and crops are guaranteed out-of-distribution, these augmentations still cut test error, most strongly random crops (Section 4.2, Figure 7).
- Randomly applied augmentations preserve the standard deviation of gradients late in training, while same-batch and fixed views lose it; late-training stochasticity correlates strongly with flatness of the minima found, measured by filter-normalized distance until the loss reaches 1.0; all augmentation strategies converge to similar flatness in the large-data limit (Section 5, Figures 8–9).

> [!notation]
> - $a$ — the prefactor of a fitted power law relating accuracy to base-sample count.
> - $c$ — the exponent of a fitted power law relating accuracy to base-sample count.

## Limits

- Exchange rates are empirical power-law fits on CINIC-10/CIFAR-10 with ResNet-18 (ImageNet validation in Appendix F); the paper states the dataset setup is specific to CIFAR-10/CINIC-10.
- The stochasticity–flatness link is a correlation across augmentation policies, not a causal account of why flat minima generalize.
- No theory: the mechanisms (extra data, invariance, stochasticity) are disentangled by experiment only.