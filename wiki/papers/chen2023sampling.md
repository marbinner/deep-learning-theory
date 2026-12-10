---
type: paper
title: "Sampling is as easy as learning the score: theory for diffusion models with minimal data assumptions"
authors: [Sitan Chen, Sinho Chewi, Jerry Li, Yuanzhi Li, Adil Salim, Anru R. Zhang]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2209.11215"
summary: "Proves that a denoising diffusion sampler outputs a distribution close in total variation to the data, with polynomial complexity, when its score estimate is accurate in L2."
review: draft
---

## What it shows

- The output of the denoising diffusion sampler is within a total variation distance of the data distribution that is bounded by three terms: the square root of the KL divergence of the data from the standard Gaussian, decaying exponentially in the final time; the discretization error, of the order of the Lipschitz constant of the score times the square root of the dimension and of the step size, plus the Lipschitz constant times the square root of the second moment and the step size, all times the square root of the final time; and the L2 score error times the square root of the final time. The assumptions are that the score of the noised data distribution is Lipschitz, that the data distribution has a finite second moment, and that the score estimate is accurate in L2 at every step (Theorem 2, Section 3.1).
- Suppose that the KL divergence is at most polynomial in the dimension and that the square root of the second moment is at most the dimension. With the final time logarithmic in the accuracy and a step size of the order of the squared accuracy over the squared Lipschitz constant times the dimension, that distance is of order the accuracy plus the score error, after a number of steps of the order of the squared Lipschitz constant times the dimension over the squared accuracy. The paper says this matches the iteration count of Langevin Monte Carlo under a log-Sobolev inequality (Section 3.1).
- For a data distribution supported in a ball of radius $R$, stopping the sampler early gives an output within a given Wasserstein distance of order two of the data, after projecting the output onto a ball of radius of the order of $R$; the number of steps grows as the third power of the dimension and the eighth power of $R$ over the twelfth power of the accuracy (Corollary 5). The total variation and the bounded-Lipschitz metric have counterparts (Corollaries 3 and 4).
- The proof bounds the KL divergence between the path measures of the exact reverse process and of the algorithm by Girsanov's theorem, together with an approximation argument for the case in which Novikov's condition need not hold. The paper says this is what lets the score error be controlled under the law of the true process rather than under the law of the algorithm (Section 4, Section 5.2).
- For a sampler built on the critically damped Langevin diffusion the same technique gives a bound no better than for DDPM (Theorem 6), and when the data distribution is the standard Gaussian and the score is exact, the KL divergence between the path measures of the reverse process and of the algorithm is at least the dimension times the step size times the final time, so that a small path divergence needs a step size of the order of one over the dimension (Theorem 7).

## Limits

- The score estimate is assumed, not derived: the paper does not analyse the training of the score network, and says that an end-to-end guarantee needs the resolution of that non-convex problem (Section 7).
- The Lipschitz score assumption rules out a data distribution supported on a lower-dimensional set. The paper says that no non-trivial total variation guarantee is possible there, because the sampler's output has full support, and that the early-stopping results in the Wasserstein distance and in the bounded-Lipschitz metric are what remain (Section 3.2).
- The constants are polynomial but of high degree in the dimension and in the radius of the support: the number of steps of Corollary 5 has the third power of the dimension and the eighth power of the radius over the twelfth power of the accuracy.
- The comparison of the iteration count with that of Langevin Monte Carlo under a log-Sobolev inequality is offered as evidence that the discretization bound is of the right order; the paper proves no lower bound for DDPM.