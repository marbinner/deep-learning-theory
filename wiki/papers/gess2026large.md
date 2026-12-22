---
type: paper
title: "Large Spikes in Stochastic Gradient Descent: A Large-Deviations View"
authors: [Benjamin Gess, Daniel Heydecker]
year: 2026
venue: "arXiv preprint"
arxiv: "2603.10079"
summary: "Proves when the loss of a two-layer linear network under SGD with one example per step spikes: with high probability if a mean logarithm is positive, with a polynomially small probability if it is negative."
review: draft
---

## What it shows

- **Setting.** A network with one hidden layer of linear units in the scaling $1/\sqrt m$, one-dimensional inputs, all labels zero, the squared loss and SGD with one example per step, drawn with fixed probabilities. The output at the input 1 and the curvature, which is the tangent kernel at that input, then follow a closed recursion (equation 1.10 of version 2).
- **Two regimes of the catapult phase (Theorem 1).** With the learning rate between two and four times the reciprocal of the initial curvature on the largest input, everything depends on the sign of the mean logarithm of the factor by which a step multiplies a small output at the initial curvature. If it is positive, the loss spikes with high probability. If it is negative, the probability of a spike falls like a power of the width.
- **The exponent.** The power is the positive number at which the mean of that power of the same factor is one.
- **Spikes are how the curvature falls.** The probability that the curvature falls by a given amount while the output stays below the scale of a large spike is exponentially small (Proposition 4.2, as Section 1.2 summarizes it).
- **SGD against full-batch descent.** Neither regime follows from the behaviour of gradient descent on the whole training set at the same learning rate. Sections 1.4.3 and 1.4.4 of version 2 give two-point datasets for both failures.
- **ReLU units.** From an asymmetric initialization a network of ReLU units splits into two copies of the linear one, one for the positive and one for the negative inputs, and the same results hold for each (Theorem 2).

## Limits

- The curvature after the spike is bounded from above: in the first regime it falls to at most some value below the initial one. The paper does not say how the final curvature is distributed.
- Labels are zero, inputs are one-dimensional and the batch has one example.
- For ReLU units the result needs the asymmetric initialization of Definition 6.1.
- A link between lower curvature and generalization is taken from other work and not studied.
