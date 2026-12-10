---
type: paper
title: "Non-vacuous generalization bounds at the ImageNet scale: a PAC-Bayesian compression approach"
authors: [Wenda Zhou, Victor Veitch, Morgane Austern, Ryan P. Adams, Peter Orbanz]
year: 2019
venue: "International Conference on Learning Representations (ICLR 2019)"
arxiv: "1804.05862"
review: draft
summary: Computes the first non-vacuous PAC-Bayes bounds on the top-1 test error of an image classifier on ImageNet, by reading the effective compressed size of a pruned, quantized MobileNet as the complexity term of the bound.
---

## What it shows

- States a PAC-Bayes bound in the Catoni form (Theorem 2.1) for the test error of a randomized classifier in terms of the Kullback–Leibler divergence from the prior and the sample size, and an Occam bound (Theorem 4.1) that bounds the KL divergence of a distribution concentrated on models of compressed size by the code length of a description of the hypothesis class.
- Introduces the *effective compressed size*: the description length of the pruned and quantized weights of a network, counted in a code that includes the locations of the surviving weights, minus a robustness adjustment — the bits gained back by counting neighbouring estimators — and uses it as the complexity term of the bound.
- Computes a non-vacuous upper bound on the top-1 test error of a stochastic classifier built from a pruned and quantized MobileNet 0.5 on ImageNet: below $96.5\%$ at $95\%$ confidence (Table 1), against a top-1 training accuracy of $65\%$, with an effective compressed size of $350$ kilobytes. This is, as far as the wiki knows, the first non-vacuous bound on a benchmark dataset with realistic architectures and models of practical size. See [[The test loss of a language model is bounded by its empirical loss and its compressed size]] for the finite-hypothesis bounds that later extend the approach to unbounded losses and to language models.
- Proves a lower bound on the entropy of a learned estimator that overfits (Theorem 6.1): the entropy of the estimator is at least a function of its expected degree of overfitting, so an estimator that distinguishes the training data from fresh data must remember a significant portion of the training set. Separately, the paper argues that any approach to controlling generalization error must selectively bound the models that are actually plausible outputs of the training procedure applied to real-world data.
- Reports that on CIFAR-10 with ResNet-56 and randomized labels, more randomization makes the trained networks harder to compress at higher sparsity — the more randomized datasets show a faster decay in training accuracy as compression increases — which the paper reads as evidence that compressibility tracks the structure in the data.

## Limits

The bound on ImageNet is computed for one pruned and quantized MobileNet, at one confidence level, and the paper says the bound is far from tight: an order of magnitude better compression — a network trained on ImageNet to 90% training and 70% testing accuracy, compressed to an effective size of 30 KiB — would yield a sharp bound. Non-vacuous bounds for AlexNet and VGG-16 are out of reach of the compression methods of the paper. The bound is on the error of a randomized classifier obtained by adding Gaussian noise around the compressed solution, and the paper does not report a bound for the deterministic learned network itself.