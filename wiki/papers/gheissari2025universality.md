---
type: paper
title: "Universality of high-dimensional scaling limits of stochastic gradient descent"
authors: [Reza Gheissari, Aukosh Jagannath]
year: 2025
venue: arXiv preprint
arxiv: "2512.13634"
summary: Proves that the limiting equations of online SGD on projection models are the same for all product noise with the first two moments of a Gaussian when weights and means are spread over the coordinates, and gives cases where this fails.
review: draft
---

## What it shows

- Studies online SGD on losses that see the input only through its projections on a fixed number of weight and mean vectors. Logistic regression, narrow two-layer networks with smooth activations and multi-index models are examples (Section 1).
- The input is a class mean plus noise with independent coordinates of mean zero and variance one.
- Proves that the overlaps follow the same ordinary differential equation as for Gaussian noise, when the means and the initial weights are spread over the coordinates (Theorem 1.3).
- Proves that the law of the projections stays close to that for Gaussian inputs for a small constant times $d \log d$ steps, as long as the norm of the weights stays bounded, both in this run and in one on Gaussian inputs from the same start (Theorem 1.4).
- Shows that the equation changes when the weights start on a coordinate axis: phase retrieval with noise whose fourth moment is not three has another limit, for all step-size constants except at most one (Proposition 5.1).
- Shows that fluctuations around a fixed point are not universal. For one link function and noise with a non-zero third moment, the limiting stochastic equation differs from the Gaussian one even when the start is spread out (Theorem 1.8).

## Limits

- The coordinates of the noise are independent. Whether this can be relaxed is left open.
- The loss must be smooth, and the noise must have many finite moments, more for losses that grow faster.
- The longer horizon of Theorem 1.4 comes without a rate, and the theorem says nothing after the weights leave a fixed ball.
