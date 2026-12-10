---
type: paper
title: "Understanding Contrastive Learning Requires Incorporating Inductive Biases"
authors: ["Nikunj Saunshi", "Jordan T. Ash", "Surbhi Goel", "Dipendra Misra", "Cyril Zhang", "Sanjeev Arora", "Sham Kakade", "Akshay Krishnamurthy"]
year: 2022
venue: "arXiv preprint arXiv:2202.14037"
arxiv: "2202.14037"
summary: Shows that transfer guarantees that depend only on the augmentations and the contrastive loss are vacuous when the augmentation distributions are disjoint, and gives a function-class-dependent guarantee.
review: draft
---

## What it shows

- When the augmentation distributions of different inputs are disjoint, any transfer bound that depends only on the augmentation distributions, the downstream labels and the contrastive loss is vacuous: there is a representation with contrastive loss no larger than any reference one whose downstream error is near chance (Lemma 4.1, Lemma 4.2, Corollary 4.1).
- The bound of HaoChen et al. (2021) becomes vacuous even for approximately disjoint augmentations, because the eigenvalue gaps it rests on shrink as the augmentations become easier to invert (Lemma 4.4).
- For representations linear in a fixed feature map, a transfer bound that depends on the function class is non-vacuous under weaker assumptions than disjointness (Theorem 4.5); instantiated on the hypercube example it explains why the linear representation class does well where the function-class-agnostic bounds say nothing (Corollary 4.2).
- In experiments, downstream performance at equal contrastive loss depends on the architecture and the training algorithm: on a Boolean hypercube a linear representation reaches 99.5% downstream accuracy at a higher contrastive loss than an MLP, and on CIFAR-10 with disjointifying "hash pixel" augmentations ViT and MLP-Mixer minimize the loss while performing near chance, while ResNet-18 is unaffected (Tables 1, Sections 5.1 and 5.3).
- Standard SimCLR augmentations on CIFAR-10 are close to disjoint: a classifier trained to recover which image an augmentation came from reaches over 99.5% accuracy (Section 5.2).

## Limits

- The theory is for finite input and augmentation sets, binary classification, and representations linear in a fixed feature map; the proofs of the hypercube instance are in the appendices of the arXiv preprint.
- The experiments show that function-class-agnostic guarantees can be vacuous in practice; they do not by themselves show which inductive bias makes a particular architecture transfer well.