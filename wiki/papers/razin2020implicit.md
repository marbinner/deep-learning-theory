---
type: paper
title: "Implicit Regularization in Deep Learning May Not Be Explainable by Norms"
authors: [Noam Razin, Nadav Cohen]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2005.06398"
summary: Constructs a 2-by-2 matrix completion problem on which gradient flow on a deep matrix factorization drives every norm to infinity while the effective rank and the distance from the infimal rank go to their minima.
review: draft
---

## What it shows

- Theorem 1: on the matrix completion problem of Equation (6) (observations $b_{1,2} = b_{2,1} = 1$, $b_{2,2} = 0$), gradient flow on a depth-$L \ge 2$ factorization from an initialization whose product has positive determinant obeys a lower bound that forces every norm and quasi-norm of the product matrix to grow as the loss falls, while the effective rank and the distance from the infimal rank of the solution set are bounded above in terms of the loss.
- Corollary 1: under the same conditions, fitting the observations drives every norm and quasi-norm to infinity, while the effective rank converges to its infimum over the solution set and the distance from the infimal rank to zero. Proposition 3: the positive-determinant condition holds with probability one half under a wide class of random initializations.
- The construction shows that on this problem minimizing norms and minimizing rank contradict each other, and gradient flow gives up the former for the latter (Section 4.2, Section 6).
- Tensor completion experiments (Figure 2): gradient descent on a CP tensor factorization from small random initialization reconstructs low-rank ground truth tensors and produces solutions of low tensor rank, with the tendency stronger for smaller initialization.

## Limits

The theorem is for one carefully chosen 2-by-2 completion problem and its extensions to larger dimensions and perturbed observations (Appendix C), for gradient flow with balanced initialization, and conditional on the sign of the determinant of the initial product matrix. The paper states that its result does not formally refute the minimum nuclear norm conjecture, whose technical assumptions the setting may not satisfy, and that the tensor experiments have no theoretical support yet.