---
type: paper
title: "Contrastive and Non-Contrastive Self-Supervised Learning Recover Global and Local Spectral Embedding Methods"
authors: ["Randall Balestriero", "Yann LeCun"]
year: 2022
venue: "arXiv preprint arXiv:2205.11508"
arxiv: "2205.11508"
summary: "VICReg, SimCLR and BarlowTwins are spectral embedding methods: their optimal representations are in closed form, and SimCLR and BarlowTwins force the representation rank to the rank of the relation matrix."
review: draft
---

> [!notation]
> - $\bm{G}$ — the relation matrix of a dataset: entry $(i, j)$ is the similarity of the two examples $i$ and $j$, as the contrastive loss itself defines it.
> - $D$ — the dimension of the input samples; $K$ is the dimension of the representation.

## What it shows

- Minimizing the VICReg loss over representations of a dataset with relation matrix $\bm{G}$ has a closed-form optimum built from the eigenvectors of the Laplacian of a complete graph minus the ratio of the invariance weight to the variance-covariance weight times the Laplacian of the graph of $\bm{G}$ (Theorem 1); the constrained problem recovers Laplacian Eigenmaps and, with a linear network, Locality Preserving Projections and, with a supervised relation matrix and the representation dimension equal to the number of classes, Linear Discriminant Analysis (Theorems 2 and 3).
- The similarity estimate of the SimCLR loss solves a graph Laplacian estimation problem (Theorem 4), and a global minimizer of the SimCLR loss is the top-$K$ singular vectors of $\bm{G}$ scaled by the square roots of its singular values, so its rank is $\min(K, \operatorname{rank}(\bm{G}))$ (Theorem 5): SimCLR forces dimensional collapse relative to the rank of the relation matrix, and recovers a generalized multidimensional scaling akin to ISOMAP (Proposition 2).
- With a deep network as the featurizer, BarlowTwins recovers kernel canonical correlation analysis with representation rank $\min(K, D, \operatorname{rank}(\bm{G}))$ (Theorem 6), and in the linear regime it recovers canonical correlation analysis and, for a supervised $\bm{G}$ when the representation dimension equals the number of classes, Linear Discriminant Analysis (Theorem 7).
- A representation learned by minimizing VICReg, SimCLR or BarlowTwins solves a downstream task exactly if and only if the left singular vectors of the target matrix associated with nonzero singular values lie in the span of the left singular vectors of $\bm{G}$ associated with nonzero singular values (Theorem 9; see Theorem 8 for any representation); over all relation matrices of rank $R$, Theorem 10 bounds the difference between the minimal downstream losses of SimCLR and VICReg, and the authors rank VICReg above BarlowTwins above SimCLR for a misaligned $\bm{G}$.

## Limits

- The results are about the global optima of the losses on a fixed dataset, not about the training dynamics: the theorems do not say that gradient descent reaches the optimum, except in the experiments of Figure 6 where it does.
- The downstream analysis is for a linear probe on the learned representation, on the training data itself, with the task encoded as a target matrix.
- The claim that VICReg should be preferred for a misaligned relation matrix follows from the closed forms of the three losses under the spectral-embedding identification; it is a ranking of the methods' optima, not a measured comparison of trained models.
