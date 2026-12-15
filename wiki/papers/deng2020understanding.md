---
type: paper
title: "Towards Understanding the Dynamics of the First-Order Adversaries"
authors: [Zhun Deng, Hangfeng He, Jiaoyang Huang, Weijie J. Su]
year: 2020
venue: "International Conference on Machine Learning (ICML) 2020"
arxiv: "2010.10650"
doi:
summary: For a wide two-layer network at random initialization with a quadratic loss, projected gradient ascent on the inner maximization of adversarial training reaches a local maximum in polynomially many steps; a small radius leaves one optimum.
review: draft
---

## What it shows

- Analyzes the inner maximization of adversarial training, the search for the perturbation of highest loss inside a ball, as a constrained non-concave optimization problem, and proves that projected gradient ascent from a start drawn uniformly in the ball reaches a point on the sphere within $O(\eta^{1/2})$ of a local maximum in $O(\eta^{-2})$ steps with high probability, for a two-layer network with softplus activations whose weights are drawn at random and whose width is at least the input dimension to the power $5/2$ (Theorem 3.1).
- Shows that with a learning rate that shrinks over time, once the iterate is on the sphere and the tangent component of $\partial f$ there is smaller than the square root of the step, the squared distance to the local maximum goes to zero, and under the schedule of the source's equation (3), with the learning rate the corollary shrinks over time, it is of that same order — of order $1$ over the step index for the source's concrete schedule (Corollary 3.1 and Remark 3).
- States that below a threshold radius on the perturbation, the sphere carries a single local optimum with high probability, which the source reads as the global one, so that in that regime projected gradient ascent finds the global maximizer (Theorem 5.1, informal); the threshold is not computed and the theorem is stated informally.
- Reports experiments on simulated two-dimensional data on a two-layer network (Figures 1, 4 and 5) and on a binary MNIST task on a multi-layer CNN (Figures 2 and 3) in which a smaller input scale, at a fixed ratio of the radius to the input scale, makes the loss landscape more regular and lets projected gradient ascent leave a local maximum faster.
- States that the analysis covers the initial phase of adversarial training, when the weights are still at their initialization, and says the landscape becomes very complicated in the later phase of training, where using a first-order method is possible to result in a cyclic dynamic (Conclusions).

## Limits

The theory is for a two-layer fully connected network with softplus activations, a quadratic loss and a small perturbation radius, at random initialization; the experiments are on a binary MNIST task on a multi-layer CNN and on simulated two-dimensional data on a two-layer network. The paper does not compare projected gradient ascent with other first-order attacks, so it says nothing about whether another first-order adversary finds higher maxima.