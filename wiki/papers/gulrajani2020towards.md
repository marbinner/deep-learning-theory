---
type: paper
title: "Towards GAN Benchmarks Which Require Generalization"
authors: [Ishaan Gulrajani, Colin Raffel, Luke Metz]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
arxiv: "2001.03653"
summary: Argues that a sample-based evaluation metric can only require generalization if estimating it needs a large model sample, proposes outperforming training-set memorization as a baseline, and builds a neural network divergence benchmark.
review: draft
---

## What it shows

- If a divergence can always be estimated with error below $\varepsilon$ from $n$ points sampled from one distribution, then the divergence between a distribution and its empirical version with $n^2$ points differs by less than $2\varepsilon$; the sample size needed to estimate a divergence therefore upper-bounds its sensitivity to diversity (Remark 1).
- A model $q$ outperforms training-set memorization under a divergence $D$ when $D(p,q)<D(p,\hat p_{\mathrm{train}})$ (Definition 1). The paper argues that a divergence which is insensitive to diversity makes this baseline nearly optimal and cannot measure whether a model generalizes.
- Neural network divergences, defined by training a discriminator network to separate two distributions, are proposed as evaluation metrics that cannot be won by memorizing the training set because a fresh model sample is needed to estimate them; the paper implements an example metric and reports experiments on image generation benchmarks (Sections 4 and 5).
- The paper reports that a small test set biases neural network divergence estimates, but finds that the small-test-set estimates remain strongly correlated with large-test-set estimates over its models (Section 4.1 and Section 5, lines 370–379 and Figure 2); Table 2 reports the sample size of memorized images needed to score better than a well-trained GAN for different metrics.

## Limits

- Remark 1 is stated for a divergence that can be estimated to uniform error from one finite sample and the source notes this requirement is slightly too restrictive; it does not give a sample complexity for the trained discriminator itself.
- The experiments are on small image generation benchmarks and compare sample-based metrics; the paper does not prove a convergence or generalization theorem for the neural network divergence estimator it trains.
- The source's own framing is evaluation: it does not settle how a joint generator-discriminator training run generalizes.

> [!notation]
> - $\varepsilon$ — the uniform estimation error of the divergence.
> - $D$ — the divergence used for evaluation; its estimator is `\hat{D}`.
> - $q$ — the model distribution.

## What this note holds

The text is arXiv's rendering of 2001.03653. The arXiv record gives 2020 as the posting year and says it is an ICLR 2019 conference paper; the venue ICLR 2019 is taken from that comment and the OpenReview record.
