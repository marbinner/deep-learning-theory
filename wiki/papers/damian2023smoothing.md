---
type: paper
title: "Smoothing the Landscape Boosts the Signal for SGD: Optimal Sample Complexity for Learning Single Index Models"
authors: ["Alex Damian", "Eshaan Nichani", "Rong Ge", "Jason D. Lee"]
year: 2023
venue: "arXiv preprint"
arxiv: "2305.10633"
summary: "Shows that online SGD on a smoothed loss learns a single-index target with about the square root of the samples that plain online SGD needs, and explains the rates by a signal-to-noise ratio."
review: draft
---

## What it shows

The inputs are standard Gaussian and the target is a known function of one hidden direction, with information exponent $\kappa\ge3$. The loss is averaged over a random displacement of the weights on the sphere.

> [!notation]
> - $\kappa$ — the information exponent of the target.
> - $s$ — the overlap of the weights with the hidden direction.

- **Theorem 1**: with the largest smoothing that it allows, online SGD needs of the order of $d^{\kappa/2}$ samples up to logarithms, plus $d$ divided by the target accuracy. Without smoothing the count is of the order of $d^{\kappa-1}$, as in [[benarous2021online]].
- **Theorem 2**: the tolerance of a correlational statistical query algorithm has to be at most of the order $d^{-\kappa/4}$, up to a power of the logarithm of the dimension and the number of queries.
- **Sections 5.1 and 5.2**, a heuristic: at each step the best learning rate makes the overlap grow by the signal-to-noise ratio of the gradient divided by $2s$. Without smoothing this gives $\dot s\approx s^{2\kappa-3}/d$ up to constants, and so a time of the order of $d^{\kappa-1}$ from a random start.

## Limits

- Theorem 1 assumes that the overlap at the start is positive and at least of the order $d^{-1/2}$. The link function is known and is the activation.
- The heuristic for the best learning rate follows the mean of the overlap. It leaves out the noise along the hidden direction and does not treat several neurons.
