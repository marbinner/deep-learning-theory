---
type: paper
title: "Old Optimizer, New Norm: An Anthology"
authors: [Jeremy Bernstein, Laker Newhouse]
year: 2024
venue: "arXiv preprint"
arxiv: "2409.20325"
summary: Argues that Adam, Shampoo and Prodigy, with their exponential moving averages switched off, are steepest descent under a particular norm, and charts a design space of optimizers as choices of norm and step size.
review: draft
---

## What it shows

- Gives the dual form of steepest descent: the update that minimizes a linear functional with a quadratic penalty is the step size, the dual norm of the gradient divided by the sharpness, times the unit vector that maximizes the inner product with the gradient (Proposition 1).
- Shows that sign descent is steepest descent under the vector $\ell_\infty$ norm (Proposition 2) and, on the flattened weights of a network, under the "max-of-max" norm, the largest $\ell_1 \to \ell_\infty$ operator norm over layers (Proposition 3); Adam with its exponential moving averages switched off is sign descent (Equations 6 and 7).
- Shows that Shampoo without accumulation makes a semi-orthogonal update, the product of the two orthogonal factors of the singular value decomposition of the gradient (Equations 15 and 16); that this matrix is the closest semi-orthogonal matrix to the gradient in Frobenius norm (Proposition 4); and that it solves steepest descent under the maximum spectral norm over layers (Proposition 5).
- Bounds the square loss of a linear predictor by a term quadratic in the spectral norm of the weight update, so that steepest descent under the spectral norm is the majorization-minimization step of that bound (Proposition 6).
- Argues that Prodigy with its exponential moving averages switched off is sign descent (Equations 28 and 29), and that, under two approximations (a dense gradient and weights still near the initialization), its step size grows until the weights escape the linearization of the loss at the initialization (Story III).
- Defines the modular norm, the maximum over layers of a scaled norm of each layer, and gives the steepest descent update under it: each layer moves along the unit matrix of its own norm that maximizes the inner product with its gradient, with one global step size (Proposition 7).
- Gives the $\ell_1 \to \ell_p$ and $\ell_p \to \ell_\infty$ induced operator norms in closed form, as the largest column norm and the largest dual row norm (Proposition 8).

## Limits

- The equivalences are for the optimizers with their exponential moving averages switched off and, for Shampoo, with their accumulators switched off; the paper says that the precise role of the exponential moving average is perhaps still open.
- The results are identities about one step of an optimizer given a gradient; the paper proves no convergence theorem, and its evidence that the choice of norm matters for training is the learning-rate-transfer literature it cites, not an experiment of its own. It separately notes that Shampoo's win of the external tuning track of the 2024 AlgoPerf competition is why Shampoo is garnering interest as a fast training method.
- The sharpness and the norm are chosen a priori, and the paper says that turning the choice of norm into a science is beyond its scope.
