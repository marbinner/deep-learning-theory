---
type: paper
title: "Uniform-in-time concentration in two-layer neural networks via transportation inequalities"
authors: [Arnaud Guillin, Boris Nectoux, Paul Stos]
year: 2026
venue: arXiv preprint
arxiv: "2603.01842"
summary: Bounds with high probability, with constants that do not grow with the training time, the distance between a two-layer network trained by online SGD with a strong ridge penalty and its mean-field limit.
review: draft
---

## What it shows

- Studies two-layer networks that average $m$ units and are trained by online SGD, one example at each step and the step size of order $1/m$, on the squared loss with a ridge penalty.
- Proves that, for a penalty above an explicit threshold ([[Ridge penalty above the contraction threshold of the neurons]]), the output at a fixed input is within order $1/\sqrt m$ of its mean-field limit with high probability, with a constant that does not depend on the training time ([[With a strong ridge penalty a two-layer network trained by SGD stays close to its mean-field limit at all times]], Theorem 1).
- Bounds the distance between the empirical distribution of the neurons and the limit in the same way. In the Wasserstein distance the rate worsens with the number of parameters of a neuron. In the sliced Wasserstein distance it does not.
- The tool is a transportation inequality for the law of all the parameters, with a constant that does not depend on the number of steps (Proposition 1).
- Extends the results to units that grow at most linearly and still have a bounded gradient, if the data and the initial neurons are bounded and the penalty is strong enough to keep the neurons in a fixed ball (Section 4).

## Limits

- The penalty has to exceed a threshold set by the bounds on the labels and the units, which does not shrink with the width. Without so strong a penalty nothing is shown.
- The high-probability bound is for each time separately, not for the largest deviation over the run.
- The units are continuously differentiable with a Lipschitz gradient, so the ReLU is excluded.
- The paper compares the network with its limit and does not say how well either fits the target. It has no experiments.
