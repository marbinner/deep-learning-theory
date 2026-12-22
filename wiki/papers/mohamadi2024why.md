---
type: paper
title: "Why Do You Grok? A Theoretical Analysis of Grokking Modular Addition"
authors: [Mohamad Amin Mohamadi, Zhiyuan Li, Lei Wu, Danica J. Sutherland]
year: 2024
venue: "International Conference on Machine Learning (ICML) 2024"
arxiv: "2407.12332"
summary: "Proves that kernel methods which treat the residues alike need a constant fraction of all points for a small squared loss on modular addition, while solutions with small weights need far fewer, and measures the tangent kernel in training."
review: draft
---

## What it shows

- In the regression form, where the input is a triple of residues, kernel regression with the tangent kernel of a two-layer quadratic network at a random initialization can fit any labels on a randomly drawn training set exactly. The width has to exceed a bound of the order of the sample size divided by the modulus, up to logarithms (Section 3.1.1, Theorem 3.1).
- No kernel method that is equivariant to permutations of the residues has a small expected squared loss on modular addition unless it sees a constant fraction of all points (Theorems 3.4 and 4.3): [[No permutation-equivariant kernel method has small squared loss on modular addition from a small fraction of the pairs]].
- Networks that fit the training set with small weights generalize from far fewer points. In the regression form it is enough that the largest weight is nearly minimal, and that the share of all points in the training set is of the order of one over the modulus, up to logarithms (Theorem 3.6). In the classification form the margin relative to the largest weight has to be nearly maximal, and the share is of the order of one over the cube root of the modulus, again up to logarithms (Theorem 4.5).
- The tangent kernel changes little until the training set is fitted and much more afterwards, in the two-layer network and in a one-layer transformer (Figures 1, 2 and 5): [[On modular addition the tangent kernel changes mostly after the training set is fitted]].
- A smaller scale of the initial weights narrows the gap between the training and the test curves and in the end closes it, in both forms (Figures 1 and 2). In the regression form the price is slower training (Section 3.2).

## Limits

- The lower bounds are for the squared loss. The authors write that a large squared loss "does not necessarily imply a large classification error" and that a lower bound on the classification error remains open (Section 4.1).
- The bounds for small weights are about solutions with that property. That training reaches them is checked in experiments, not proved (Figures 3 and 4).
- The experiments use gradient descent with a tiny penalty on the largest absolute weight, which is meant to emulate the bias of Adam.
- The change of the tangent kernel is reported as the norm of a difference, without dividing by the size of the kernel. The paper gives no number of seeds for it.
