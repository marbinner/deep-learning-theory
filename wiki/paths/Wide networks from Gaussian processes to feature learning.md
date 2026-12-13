---
type: path
summary: The infinite-width limits of neural networks, what the kernel limit explains about training and generalization, and where a finite or differently scaled network learns features instead.
prerequisites: []
review: draft
---

For a reader who trains networks and wants to know what happens to them as they grow wide: which limits exist, what each one makes solvable, and what each one leaves out. At the end they will know why a wide network at initialization is a Gaussian process, and why gradient descent on it can become kernel regression. They will also know why that limit learns no features, and which other limits and corrections recover feature learning.

## Steps

1. [[Gaussian processes]]: a distribution over functions fixed by a mean and a covariance kernel, with the exact posterior of regression under it.
2. [[Neural network Gaussian process]]: an infinitely wide network with Gaussian weights is a Gaussian process at initialization, with a covariance that a recursion over the layers computes.
3. [[Kernel methods]]: reproducing kernel Hilbert spaces and kernel ridge regression, the language in which the next limit is stated.
4. [[Neural tangent kernel]]: the kernel that governs gradient descent on a network in the infinite-width limit, in which the network moves little from its initialization.
5. [[Lazy training]]: the regime in which a network behaves as its linearization around initialization, and the two ways to reach it: a large scale of the output and the width of a sum of units.
6. [[Random features model]]: a two-layer network whose first layer is random and frozen, the simplest model in which the kernel picture is computed exactly.
7. [[Infinite-width limits]]: the limits side by side, and how they differ in what they keep of training.
8. [[Mean-field limit]]: another infinite-width limit of a two-layer network, in which the neurons form a distribution and training is a Wasserstein gradient flow, and in which the features move.
9. [[Feature learning after one gradient step]]: a single large step on the first layer already adds a low-rank spike aligned with the task to random features, a first departure from the kernel.
10. [[Finite-width corrections]]: what changes when the width is finite, as corrections in inverse width around the limits, and where the limits stop describing the network.
11. [[Tensor programs]]: a calculus that derives the infinite-width limit of any architecture built from standard operations, and the scaling of parameters under which features still learn as the width grows.
