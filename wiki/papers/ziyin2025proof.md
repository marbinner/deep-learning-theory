---
type: paper
title: "Proof of a perfect platonic representation hypothesis"
authors: ["Liu Ziyin", "Isaac Chuang"]
year: 2025
venue: "arXiv preprint"
arxiv: "2507.01098"
summary: Proves that two embedded deep linear networks trained by SGD on different invertible views of the same data reach a perfectly aligned representation at every pair of layers, and lists at least six ways the alignment breaks.
review: draft
---

## What it shows

- In an [[Embedded deep linear network|embedded deep linear network]] (a product of trainable weight matrices sandwiched between frozen invertible matrices, trained on squared loss against a linear target with additive noise), every global minimum is characterized by two equations: the product of two adjacent layers equals a fixed matrix up to sign, and the Gram matrices of the two layers are proportional (Equations 53 and 54 in the proof of Theorem 1).
- Theorem 1: two such networks of any width, depth and initialization, trained on different invertible views of the same data by stochastic gradient descent, have every pair of layers — within one network or across the two — perfectly aligned in the sense of [[Perfect layer alignment]]: the inner products between pairs of inputs agree up to one constant (Section 2, Theorem 1).
- The mechanism is the implicit regularization of stochastic gradient descent, the expected squared gradient norm ("entropy"), which selects one point of the symmetry orbit of the loss; most global minima are not aligned (Section 3), and gradient flow conserves quantities that make its solution initialization-dependent, so it does not reach perfect alignment (Section 5).
- At least six ways the perfect alignment breaks: weight decay, gradient flow, transformations of the label, convergence to a saddle or local minimum, data heterogeneity beyond a shared view, and the edge of stability preventing SGD from reaching very sharp aligned solutions (Section 5).
- In this model the same entropic force that produces the perfectly aligned solution produces progressive sharpening of the loss landscape during training (Section 5).

## Limits

- The theorem is for the embedded deep linear network: linear layers, squared loss, a linear target plus independent noise with full-rank covariance, and SGD at a small learning rate; the authors leave open whether the result extends to nonlinear models (Remark after Theorem 1's proof, Section 4).
- The two networks are trained on views of one dataset with the same labels, each view an invertible linear transform of the inputs: the input transformation may be any invertible matrix, but the data are otherwise identical; the authors note that training on completely unrelated data shows no alignment, citing Tjandrasuwita et al. (2025) (Section 1).
- The note is an exposition: its abstract states that it elaborates on and explains in detail a proof given earlier by the same authors, which it cites but does not reproduce.
- The alignment is proved at global minima of a surrogate that captures the leading effect of the learning rate and the gradient noise of SGD; the authors discuss that SGD cannot reach arbitrarily sharp solutions (Section 5, edge of stability).
