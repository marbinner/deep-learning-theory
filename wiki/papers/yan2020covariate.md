---
type: paper
title: "Covariate Regularized Community Detection in Sparse Graphs"
authors:
  - Bowei Yan
  - Purnamrita Sarkar
year: 2021
venue: "Journal of the American Statistical Association, 116(534), 734-745"
arxiv: "1607.02675"
doi: 10.1080/01621459.2019.1706541
summary: Clusters a sparse graph together with sub-Gaussian covariates by convex optimization, and bounds the spectral misclassification error of the combined estimate under weak assortativity.
review: draft
---

## What it shows

- A community detection method for sparse graphs whose convex optimization combines the graph's adjacency structure with a covariate kernel, for any number of clusters and covariates drawn from sub-Gaussian mixtures with unequal, possibly anisotropic, covariance (Section 2.1, Theorem 1).
- A spectral misclassification bound: the number of misclassified nodes is at most a constant times the largest cluster size times the squared Frobenius error of the combined estimate (Theorem 2), so a bound on the error of the combined matrix turns into a bound on the clustering error.
- For the sparse graph alone, a small constant error rate is achieved under weak assortativity, a positive gap between the within-cluster and the largest across-cluster edge probabilities, a much broader regime than the strong assortativity of earlier guarantees (Proposition 1 and Remark 2).
- With covariates added, the separation improves by a term proportional to the covariate signal, and the squared Frobenius error of the combined estimate stays bounded when the graph alone does not separate the clusters (Theorem 1).
- Experiments on synthetic sparse graphs and on two real networks, the Mexican political blogs and a Weddell sea trophic dataset, where the covariate-regularized method lowers the error rate relative to the graph alone (Section 4).

## Limits

- The graph is sparse with $O(n)$ edges and constant within- and across-cluster probabilities; the results are error bounds at a constant separation, not information-theoretic thresholds.
- The covariates are sub-Gaussian mixtures in fixed dimension; the setting of the paper is a moderate number of covariate dimensions, unlike the high-dimensional covariates of the contextual stochastic block model.
- The bounds hold with a constant that depends on the number of clusters, the cluster-size ratio and Grothendieck's constant, so the error rate is small and constant rather than vanishing.