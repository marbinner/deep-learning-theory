---
type: paper
title: "Neural Quadratic Forms: A Unified Minimal Model for Sudden Learning and Scaling Laws"
authors: [Liu Ziyin, Yizhou Xu, Tomaso Poggio, Isaac Chuang]
year: 2026
venue: "arXiv preprint"
arxiv: "2608.13335"
summary: Argues that a layer whose units can be permuted is, at small weights, a quadratic form in those units, and proves that training such a form closes on two moments of the units at every width.
review: draft
---

## What it shows

- If the output of a layer is unchanged when its units are permuted, is three times differentiable, and has zero gradient in a unit whose weights are zero, then its expansion at zero weights is a sum over units of one quadratic form, with an error of third order (Theorem 1). The matrix of the form is worked out for perceptrons, convolutions, attention and mixtures of experts (Section 3).
- Minibatch SGD on such a quadratic form is determined by the sum of the units and the sum of their outer products, exactly and at every step (Theorem 2).
- The same training trajectory is therefore reached by a form of small width, set by the span of the data matrices and not by the original width, after rescaling the matrix and the learning rate (Theorem 3).
- With weight decay or Polyak momentum, the state at a step is determined by the history of the two moments (Corollary 2 in Appendix B.3).
- When the data matrices commute, gradient flow reduces to equations of Lotka–Volterra type for the modes, which can be solved in further special cases (Section 5). Under an assumed power law for the spectra, the loss falls as a power of time (Section 6).

## Limits

The quadratic form is the leading term at small weights. The paper gives no bound on how far the trained network drifts from it, and reports in experiments that the approximation fails at large initialization (Limitations, item 1). ReLU units at the origin, biases and normalization layers fall outside the theorem (item 2). The closure results do not cover Adam, which the paper follows in experiments only (item 5). The power-law spectra are assumed (item 4).
