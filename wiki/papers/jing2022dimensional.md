---
type: paper
title: "Understanding Dimensional Collapse in Contrastive Self-supervised Learning"
authors: ["Li Jing", "Pascal Vincent", "Yann LeCun", "Yuandong Tian"]
year: 2022
venue: "In Proceedings of the 10th International Conference on Learning Representations (ICLR) 2022"
arxiv: "2110.09348"
summary: Shows that contrastive self-supervised learning suffers dimensional collapse, gives two mechanisms in linear toy models — strong augmentation and the implicit regularization of over-parametrized linear networks — and proposes DirectCLR.
review: draft
---

## What it shows

- A SimCLR model trained on ImageNet for 100 epochs has a 128-dimensional embedding whose covariance spectrum has a number of singular values that drop to zero, so the embedding vectors occupy a lower-dimensional subspace (Section 3, Figure 2).
- In a one-layer linear model trained with InfoNCE by gradient flow, the update matrix $X$ is the difference of a weighted data covariance and a weighted augmentation covariance (Lemma 2); when augmentation is strong enough that $X$ has a negative eigenvalue, the weight matrix has vanishing singular values and the embedding covariance is low-rank (Theorem 1, Corollary 1).
- In a two-layer linear model under small augmentation, the right and left singular vectors of the two weight matrices align (Theorem 2), and the singular values then grow at rates proportional to themselves (Theorem 3), so the product of the two layers and the embedding covariance become low-rank (Corollary 2): an implicit regularization that acts only in networks with more than one layer (Appendix C).
- A linear projector needs only a diagonal weight matrix (Proposition 1) and only a low-rank one (Proposition 2); on that basis DirectCLR applies InfoNCE to a normalized sub-vector of the representation and beats SimCLR with a trainable linear projector on ImageNet linear probes (Section 6).

## Limits

- The theorems are proved for linear models trained by gradient flow; the extension to deeper and nonlinear networks is empirical (Appendix C).
- The empirical observation of collapse is for one SimCLR model on ImageNet with a 128-dimensional embedding, not a survey across datasets and architectures.