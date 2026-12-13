---
type: path
summary: "Single-index and multi-index targets, the information exponent, staircases and sparse parity: what a network learns beyond its kernel, and how many samples and steps that takes."
prerequisites: []
review: draft
---

For a reader who trains networks and wants to know what a network learns when its target depends on the input only through a few unknown directions, and where that learning goes beyond what a kernel method on fixed features can do. At the end they will know the settings in which feature learning on a low-dimensional target is proved — the sample sizes and step counts each takes — and where the theory stops: two-layer networks, synthetic targets, and one open problem beyond them.

## Steps

1. [[Lazy and rich regimes]]: the scale of the initialization decides whether training keeps the features fixed, as a kernel method does, or changes them; the rich end is where the rest of this path happens.
2. [[Limitations of the kernel regime]]: target functions that a trained network learns efficiently and that any rotationally invariant kernel method needs a power of the dimension more samples for.
3. [[Single-index models]]: the simplest setting in which a feature must be found — the labels depend on the input through one unknown direction, so the learner's only problem is to find it.
4. [[Information exponent]]: the degree of the first non-zero term of the link at zero correlation, which sets how many samples online SGD needs to find the direction: linear, quasi-linear or a power of the dimension.
5. [[Feature learning after one gradient step]]: one large step on the first layer of a two-layer network already adds a low-rank spike aligned with the task to random features, and a batch reaching a power of the dimension learns the target's leading subspace.
6. [[Multi-index models]]: the target depends on a low-dimensional subspace of the input; the first layer has to learn that subspace before the target can be fit, and the sample size falls from a power of the dimension towards the information-theoretic bound as the first layer is trained longer.
7. [[Staircase functions]]: hierarchical Boolean targets whose monomials are built up one coordinate at a time, on which two-layer networks provably learn one monomial at a time and the order sets the cost of learning.
8. [[Staircase property]]: the property a target has when its non-zero monomials can be ordered so each adds a bounded number of coordinates, and the leap complexity that measures how many.
9. [[Sparse parity]]: a parity over a few hidden coordinates — statistically easy but hard for any method that reads only noisy correlations, and trained by SGD it shows a long plateau that hides steady progress.
10. [[Feature learning in deep non-linear networks]]: where the path ends — the open problem of which features gradient descent learns beyond two-layer networks and beyond synthetic targets.
