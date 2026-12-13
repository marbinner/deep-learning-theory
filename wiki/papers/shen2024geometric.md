---
type: paper
title: "Geometric Analysis of Unconstrained Feature Models with d=K"
authors: [Yi Shen, Shao Gu]
year: 2024
venue: "arXiv preprint"
arxiv: "2407.10702"
summary: Proves that the unconstrained features model with the cross-entropy loss, and with the squared loss, has no spurious local minima and only strict saddles when the feature dimension equals the number of classes.
review: draft
---

## What it shows

- Studies the unconstrained features model with weight decay on the classifier, the features and the bias, and balanced classes, in the case that the earlier landscape results left out: a feature dimension equal to the number of classes.
- Proves that with the cross-entropy loss every local minimizer is a global minimizer, and every other critical point has a Hessian with a negative eigenvalue (its Theorem 1.1). This answers positively the conjecture of [[zhu2021geometric]].
- Proves the same for the squared loss (its Theorem 1.2), the case of [[zhou2022optimization]].
- The key step is a rank bound (its Lemma 3.1). At a critical point of the cross-entropy model, the classifier and the feature matrix have equal rank, at most the number of classes minus one, because each column of the gradient of the loss in the logits sums to zero. So a square classifier still has a null space. The direction of negative curvature of [[zhu2021geometric]], which lies in that null space, is then available.

## Limits

The results are about the unconstrained features model, like those of [[zhu2021geometric]] and [[zhou2022optimization]]: the last-layer features are free variables, and the layers below are not analysed. The paper is a short preprint on arXiv. Its two versions are of July 2024, and the arXiv page names no journal or conference. It has no experiments.
