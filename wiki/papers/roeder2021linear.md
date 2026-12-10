---
type: paper
title: "On Linear Identifiability of Learned Representations"
authors: [Geoffrey Roeder, Luke Metz, Diederik P. Kingma]
year: 2021
venue: Proceedings of the 38th International Conference on Machine Learning, PMLR 139:9030–9039
arxiv: "2007.00810"
summary: Shows that a broad family of discriminative models, including supervised classifiers and self-supervised language and image models, has a representation function that is identifiable up to an invertible linear transformation of it.
review: draft
---

## What it shows

- A family of discriminative models assigns the probability of a target context given an input and a set of candidates as a softmax over the inner product of a representation of the input and a context map of the target.
- Theorem 1 shows that if two members of this family assign the same conditional distribution, then their representations and context maps are related by invertible linear transformations, under a diversity condition on the targets in $S$.
- The family contains supervised classification, contrastive predictive coding, masked language modelling and the triplet loss, which the paper reduces to the canonical form in Appendix D.
- The experiments report that representations learned by members of the family approach equality up to a linear transformation as the dataset, the network capacity or the optimization progress grows.

## Limits

The theorem is a statement about two models that assign exactly the same conditional distribution, so it is an asymptotic statement about the limit of infinite data; the experiments are evidence that finite runs approach the limit. It does not identify the parameters of a network, which the paper says is not reasonably satisfiable for a deep network, and it does not say that the linear transformation is close to the identity: two solutions can differ by any invertible matrix.

## Relations

The notion of identifiability up to a linear transformation is taken from nonlinear ICA, [[khemakhem2020variational]] among others, which the paper cites.
