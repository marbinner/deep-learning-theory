---
type: paper
title: "On the difficulty of training Recurrent Neural Networks"
authors: ["Razvan Pascanu", "Tomas Mikolov", "Yoshua Bengio"]
year: 2013
venue: "Proceedings of the 30th International Conference on Machine Learning, PMLR 28(3):1310-1318"
arxiv: "1211.5063"
summary: Analyses the vanishing and exploding gradient problems of recurrent networks as a product of Jacobians, gives a spectral condition for each, and proposes gradient-norm clipping and a regularizer for the two.
review: draft
---

## What it shows

- Writes the gradient of a recurrent network as a sum over time steps of products of as many Jacobians as the lag, and shows that a large time lag multiplies the error by a product of matrices (Section 2.1, Eq. (5)).
- Proves that if the absolute value of the largest eigenvalue of the recurrent weight matrix is below the reciprocal of the bound on the absolute derivative of the activation, then the long-term components of the gradient go to zero exponentially fast with the lag (Section 2.1, Eqs. (6) and (7)).
- States the converse as a necessary condition for exploding gradients: the largest eigenvalue must exceed the reciprocal of that bound for the long-term components to grow; the linear case is proved in the supplementary analysis, which assumes the recurrent matrix is diagonalizable (Section 2.1 and the appendix "Analytical analysis of the exploding and vanishing gradients problem").
- Argues from a dynamical-systems picture that crossing a boundary between basins of attraction is a sufficient condition for a gradient to explode, and that crossing a bifurcation is neither necessary nor sufficient for the gradients to explode (Section 2.2).
- Proposes clipping the gradient norm when it exceeds a threshold, and a regularizer that keeps the long-term components from vanishing, and reports experiments on synthetic pathological tasks and on polyphonic music and language modelling (Sections 3 and 4).

## Limits

- The spectral condition is a statement about the size of the gradient, not about what training finds: a small gradient can still be informative, and the paper does not claim that its condition is necessary for learning a long dependency.
- The nonlinear sufficient condition bounds the Jacobian by the product of the norms of the recurrent matrix and the diagonal of activation derivatives; the appendix's power-iteration argument for the converse assumes a diagonalizable recurrent matrix (appendix, after Eq. (13)).
- The dynamical-systems argument about basin boundaries is stated as a sufficient condition and illustrated, not proved for a general input-driven network (Section 2.2).
- The experiments are small recurrent networks on synthetic tasks, three polyphonic music datasets and a character-level language-modelling corpus; they do not test the architectures of current language models.
