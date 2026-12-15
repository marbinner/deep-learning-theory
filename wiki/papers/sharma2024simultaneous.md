---
type: paper
title: "Simultaneous linear connectivity of neural networks modulo permutation"
authors: [Ekansh Sharma, Devin Kwok, Tom Denton, Daniel M. Roy, David Rolnick, Gintare Karolina Dziugaite]
year: 2024
venue: "European Conference on Machine Learning and Principles and Practice of Machine Learning (ECML PKDD) 2024, Lecture Notes in Computer Science"
arxiv: "2404.06498"
doi: "10.1007/978-3-031-70368-3_16"
summary: Separates weak, strong and simultaneous linear connectivity modulo permutation, shows existing evidence supports only the weak notion, and measures that one permutation aligns whole SGD and pruning trajectories.
review: draft
---

## What it shows

- Distinguishes three claims of increasing strength about linear connectivity modulo permutation (LC mod P): weak LC mod P (for each pair, some permutation connects them), strong LC mod P (for each network, one permutation connects it to all the others), and simultaneous weak LC mod P (one permutation aligns two whole training or sparsification trajectories). It argues that [[entezari2022role]] states the conjecture in a form often misquoted as the weak notion, when in fact it makes the strictly stronger claim that one permutation of each network removes the barrier between it and any other network in the class.
- Observes that the existing empirical evidence supports only weak LC mod P, and that strong LC mod P would imply that the loss landscape is convex after accounting for permutation, and would allow linear interpolation between three or more independently trained models without increased loss (abstract, Section 4) — while noting in Appendix 0.B that the definitions give only necessary but not sufficient conditions for convexity modulo permutation: a set satisfying SLC mod P is not necessarily convex, and additional requirements are needed for convexity to hold (Appendix 0.B, lines 755-758).
- Measures, on VGG-16 with layer normalization trained on CIFAR-10, that a single permutation computed at the end of two independent SGD runs keeps the loss barrier between the two training trajectories low at every time of training, and that the same permutation aligns child networks spawned from the parents (Section 5.1, Figure 1).
- Measures that a permutation found on dense trained networks also aligns the whole sequences of iteratively pruned (IMP) subnetworks of two independently trained networks, and that pruning masks can be transported between independently trained networks modulo permutation (Section 5.2, Figure 2).
- Provides the first evidence that strong LC mod P may hold in some settings: the barrier among three networks, aligned through a reference network, decreases as the width grows, though it stays much larger than the directly aligned barrier (Section 5.3, Figure 3).

## Limits

The findings on trajectories and pruning are empirical and confined to the architectures and datasets the paper studies (VGG-16, ResNet-20, MLPs on CIFAR-10, MNIST, SVHN, CIFAR-100); the paper does not prove that any permutation exists, and it notes that a failure to find one is not evidence against LC mod P. The width study of strong LC mod P is a measurement among three networks, not a proof, and the paper states that evidence for strong LC mod P is otherwise scant.