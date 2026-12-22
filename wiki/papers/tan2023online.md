---
type: paper
title: "Online Stochastic Gradient Descent with Arbitrary Initialization Solves Non-smooth, Non-convex Phase Retrieval"
authors: [Yan Shuo Tan, Roman Vershynin]
year: 2023
venue: "Journal of Machine Learning Research 24(58):1-47"
arxiv: "1910.12837"
summary: "Proves that online SGD with a constant learning rate of order one over the dimension solves noiseless phase retrieval from any start with about d log d fresh samples."
review: draft
---

## What it shows

- Studies the recovery of a vector from the absolute values of its projections on random vectors, by online SGD on the squared error between absolute values, with one fresh sample for each step and no noise. This is also the randomized Kaczmarz method (Section 1).
- Theorem 1.2: with a learning rate of a small constant over $d$ and from any start there is a time of order $d\log d$ after which the error falls geometrically, with a probability of at least 0.8 minus terms that vanish with the dimension. For large $d$ the learning rate can be $1/d$.
- Follows the squared length of the estimate and its inner product with the signal, which form a Markov chain in two dimensions whose steps do not depend on the dimension up to scale (Section 2, Theorem 2.1).
- Section 2.6 explains the escape from a small inner product with a linear diffusion that starts from the random overlap and has the noise of the steps. After a constant times $\log d$ of time the inner product is Gaussian with a variance of order one.
- The proof compares the chain with a simpler one to show that the inner product is not concentrated near zero.

## Limits

- The diffusion of Section 2.6 is a heuristic: "In our rigorous analysis, we will not adopt this approach" is how the paper introduces the proof (Section 2.7). The proof gives the order of the time and not its law.
- The success probability is a constant. The samples are uniform on a sphere, which the paper calls almost the same as Gaussian.
