---
type: paper
title: "Contrastive Learning with Hard Negative Samples"
authors: ["Joshua Robinson", "Ching-Yao Chuang", "Suvrit Sra", "Stefanie Jegelka"]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2010.04592"
summary: Argues that useful negatives are true negatives that the embedding finds hard, and proves that its hardness-biased sampling distribution converges to the worst case over true negatives as the concentration parameter grows.
review: draft
---

## What it shows

- Two principles for negatives: sample only true negatives, whose latent class differs from the anchor's, and up-weight the ones the embedding currently finds similar (Section 3).
- A sampling distribution that up-weights points near the anchor by an exponential factor of their similarity to it, rewritten so that its two expectations can be estimated by importance sampling from samples the method already has — one positive sample and the batch (Equations 2–4, Section 5.1); the debiased objective of [[chuang2020debiased]] is the case of no hardness, the concentration parameter at $0$.
- As the concentration parameter grows without bound the objective converges to the worst-case objective over distributions supported on true negatives (Proposition 3), and the optimal embeddings of that worst-case limit are class-invariant and solve a ball-packing problem on the sphere (Theorem 4), with a bound on the error of a one-nearest-neighbour classifier in terms of the excess loss (Theorem 5).
- Empirically, hard sampling speeds training up on STL10 and CIFAR-100 (Section 6.3, Figure 11: with weighted $k$-nearest neighbours, 60 epochs on STL10 and 125 on CIFAR-100 at a concentration parameter of $1$ reach what SimCLR reaches in 400), and a larger concentration parameter does not always help in the unsupervised setting: with true positives as anchors, accuracy rises with it monotonically until it converges, which the source reads as the cost of correcting false negatives only approximately (Section 6.1, Figure 4).

## Limits

- The theory is about the population objective and its minimizers over measurable embeddings, not about training dynamics or about a trained network; Theorem 4 supposes a finite set of classes and the worst-case negative distribution.
- Conditioning on true negatives is only approximated in practice, since the positive distribution is replaced by augmentations; the source states that this correction is partial and harmful when the concentration parameter is large (Section 6.1).
- The concentration parameter is a hyperparameter that has to be tuned, and the source's own ablation shows the accuracy is not monotone in it in the unsupervised setting (Section 6.1, Figure 4).
