---
type: paper
title: "Towards Principled Methods for Training Generative Adversarial Networks"
authors: [Martin Arjovsky, Léon Bottou]
year: 2017
venue: "International Conference on Learning Representations (ICLR 2017)"
arxiv: "1701.04862"
summary: Shows that with disjoint or low-dimensional supports an optimal discriminator is perfect, so the generator's gradient vanishes for the original cost and has infinite variance for the non-saturating one.
review: draft
---

## What it shows

- If the supports of the data and the generator are disjoint compact sets, there is a smooth optimal discriminator that is constant, with zero gradient, on both supports (Theorem 2.1); the same holds when the supports lie on two low-dimensional manifolds that do not perfectly align (Theorem 2.2).
- Under those conditions the Jensen–Shannon divergence is $\log 2$ and both Kullback–Leibler divergences are infinite (Theorem 2.3).
- If the discriminator is within a distance of the optimal one, the gradient of the generator's original objective, the logarithm of one minus the discriminator's output, is bounded by a constant times that distance, so it vanishes as the discriminator improves (Theorem 2.4 and Corollary 2.1).
- The non-saturating objective, minus the logarithm of the discriminator's output, has at the optimum the gradient of the reversed Kullback–Leibler divergence minus twice the Jensen–Shannon divergence at the optimum, so it rewards the inverted divergence (Theorem 2.5); with a noisy optimal discriminator its gradient has infinite variance (Theorem 2.6).
- Adding continuous noise to the inputs of the discriminator makes the two distributions absolutely continuous (Theorem 3.1).

## Limits

- The perfect-discrimination results assume the two distributions are supported on disjoint compact sets or on low-dimensional manifolds that do not perfectly align; the paper argues that these are the typical situation for images but does not prove that every trained generator meets them.
- The vanishing-gradient theorem bounds the gradient of an approximation to the optimal discriminator; it is not a statement about the gradient at a discriminator reached by a particular training run.
- The instability theorem takes the error of the discriminator to be white noise, independent at every input and independent of its gradient; the paper says this decorrelation assumption is too strong and reports experiments in its place.
