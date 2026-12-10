---
type: paper
title: "Dissecting Adam: The Sign, Magnitude and Variance of Stochastic Gradients"
authors: ["Lukas Balles", "Philipp Hennig"]
year: 2018
venue: "International Conference on Machine Learning (ICML)"
arxiv: "1705.07774"
summary: Interprets Adam as sign descent with per-coordinate variance adaptation, shows the two aspects apart, and isolates the sign as the part that harms generalization in the examples where adaptive methods generalize badly.
review: draft
---

## What it shows

- **Adam as two aspects** (Section 1.1): the update of [[Adam]] factors as the sign of its averaged gradient times a factor $\sqrt{1/(1+\hat\eta^2)}$ set by the relative variance of each coordinate, so the direction of the update in each coordinate is the [[Sign descent (definition)|sign]] of the averaged gradient and its magnitude is the global step size times that factor, which shortens coordinates of high relative gradient variance. The two aspects are taken apart into sign descent (no variance adaptation) and variance adaptation on the gradient (no sign), and the four possible recombinations of the two are compared experimentally.
- **When the sign helps** (Section 2, Eq. (13)-(14)): on a stochastic quadratic problem the expected decrease of one optimally sized step of sign descent over that of the gradient is governed by two quantities — the fraction of diagonal mass of the Hessian, $p_{\mathrm{diag}}$, and the interaction of the noise with the eigenvalues. The sign direction is expected to help on problems that are noisy, ill-conditioned and diagonally dominant.
- **A convergence result for variance adaptation without the sign** (Theorem 1): variance-adapted steps on a smooth strongly convex objective with a bound on the total variance converge at the rate $O(1/t)$ of gradient descent, for an idealized method with exact variance factors.
- **The sign, not the adaptivity, is what generalizes badly** (Section 5, Lemma 2, Lemma 3): in the binary least-squares examples of Wilson et al. 2017 where full-batch adaptive methods iterate towards a solution that generalizes arbitrarily badly, plain [[Sign descent (definition)|sign descent]] does the same, while the variance-adapted method m-svag, whose first step is a gradient step, does not.

## Limits

- The comparison of update directions on the stochastic quadratic problem is a comparison of the expected decrease of a single optimally sized step, not a convergence statement; the paper says the local quantities make "a general and conclusive comparison impossible".
- The Theorem 1 result is for an idealized variance-adapted method with exact variance factors, which the paper calls a motivation for the strategy and not a statement about its performance with estimated factors.
- The experiments on sign descent, variance adaptation and generalization are on small convolutional networks, a wide residual network and a character-level LSTM, each with its own tuned step size; they are observations on those problems.