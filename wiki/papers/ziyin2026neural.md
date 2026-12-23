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
- If the width is above a number that the span of the data matrices sets, a form of that smaller width, with a rescaled matrix and learning rate, has the same outputs on the training inputs at every step of SGD with the same batches (Theorem 3). The number is $r+1$, where $r$ is the dimension of the span, over the training inputs, of the columns of the matrices of the form and of its linear coefficients, so that $r$ is at most the number of weights of one unit. The matrix in the sum over units is multiplied by $(r+1)/m$ and the learning rate by $m/(r+1)$. The new units are built from the first two moments of the old ones and are not a subset of them (Appendix A.11).
- Without the condition on the gradient, terms that are linear and quadratic in the sum of the units stay in the expansion (Theorem 12 in Appendix B.1), and Theorem 2 covers them. For stacked quadratic forms the moments of all layers close together (Theorem 14 in Appendix B.4).
- The smaller form exists for stacked quadratic forms as well (Theorem 15 in Appendix B.4). For layer $l$, let $r_l$ be the dimension of the same span, taken over the training inputs and over all steps of the run of the original model. If every width is above $r_l+1$, there is a model with the widths $r_l+1$, rescaled matrices and one learning rate for each layer that has the same outputs on the training inputs at every step. The paper says that Theorem 3 generalizes "in the same way" and gives no separate proof.
- With weight decay or Polyak momentum, the state at a step is determined by the history of the two moments (Corollary 2 in Appendix B.3).
- When the data matrices commute, gradient flow reduces to equations of Lotka–Volterra type for the modes, which can be solved in further special cases (Section 5). Under an assumed power law for the spectra, the loss falls as a power of time (Section 6).

## Limits

Theorems 3 and 15 compare two quadratic forms on the training inputs. They do not say that a narrow network repeats the run of a wide network that is not a quadratic form. In Theorem 15 the smaller widths depend on the run of the original model.

The quadratic form is the leading term at small weights. The paper gives no bound on how far the trained network drifts from it, and reports in experiments that the approximation fails at large initialization (Limitations, item 1). In teacher-student runs from very small weights, the form and the network agree for about the first 100 of 2,000 steps (Appendix C, Figure 6). ReLU units at the origin, biases and normalization layers fall outside the theorem (item 2). The closure results do not cover Adam, which the paper follows in experiments only (item 5). The power-law spectra are assumed (item 4).

> [!notation]
> - $r$ — the dimension of the span of the coefficients of the form over the training inputs; $r_l$ is the same for layer $l$, taken over all steps of the run as well.
