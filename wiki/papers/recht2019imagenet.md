---
type: paper
title: "Do ImageNet Classifiers Generalize to ImageNet?"
authors: [Benjamin Recht, Rebecca Roelofs, Ludwig Schmidt, Vaishaal Shankar]
year: 2019
venue: Proceedings of the 36th International Conference on Machine Learning, PMLR 97, 5389–5400
arxiv: "1902.10811"
summary: Builds new CIFAR-10 and ImageNet test sets by repeating the original collection procedures, and finds that trained classifiers lose 3 to 15 percent accuracy while keeping their ranking.
review: draft
---

## What it shows

- Builds new test sets for CIFAR-10 and ImageNet by closely following the original dataset creation processes, and evaluates a broad range of trained classifiers on both the original and the new test sets (Section 3).
- Finds accuracy drops of 3% to 15% on CIFAR-10 and 11% to 14% on ImageNet (Section 1 and Figure 1).
- Finds that the relative order of the models is almost exactly preserved, and that accuracies on the original and new test sets follow a linear function with slope greater than one: about 1.7 for CIFAR-10 and 1.1 for ImageNet (Figure 1 and Section 5.1).
- Argues that the drops are not explained by adaptive overfitting to the original test set, and attributes them mainly to a distribution gap between the original and the replicated data distribution (Section 5.2).
- Gives a model in which each image has a scalar difficulty and each model a skill, which produces a linear relation between accuracies on two test sets on a probit scale (Section 5.3).

## Limits

- The study covers two image-classification benchmarks and a broad range of models — convolutional networks, random-feature models and Fisher vectors — not other data modalities.
- The new test sets are a second sample from a distribution that the paper can only try to match; the paper cannot certify that the two distributions are identical, and it separates adaptivity from the distribution gap only indirectly (Section 2.1 and Section 5).
- The difficulty model of Section 5.3 is offered as a plausible account of the linear fit and not as the explanation of the observed drops.