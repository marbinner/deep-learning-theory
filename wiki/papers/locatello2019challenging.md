---
type: paper
title: "Challenging Common Assumptions in the Unsupervised Learning of Disentangled Representations"
authors: [Francesco Locatello, Stefan Bauer, Mario Lucic, Gunnar Rätsch, Sylvain Gelly, Bernhard Schölkopf, Olivier Bachem]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning, PMLR 97:4114–4124"
arxiv: "1811.12359"
summary: Proves that unsupervised disentanglement is impossible for arbitrary generative models with a factorized latent prior, and reports a large experimental study of disentanglement methods and metrics.
review: draft
---

## What it shows

- Theorem 1 states that for a latent vector of dimension greater than one with a factorized density, there is an infinite family of bijections of its support whose Jacobian has all entries nonzero almost everywhere and which preserve its distribution (Section 3, Appendix A).
- The paper uses Theorem 1 to argue that an unsupervised disentanglement method, which sees only observations, cannot distinguish two latent parametrizations related by such a transformation, so inductive biases on both the model and the data are required.
- It trains more than 12,000 models with six unsupervised disentanglement methods on seven data sets and reports that random seeds and hyperparameters matter more than the objective, that unsupervised model selection does not reliably find good runs, and that higher disentanglement scores did not consistently reduce downstream sample complexity (Sections 4–5).

## Limits

Theorem 1 concerns a factorized latent prior and the existence of entangled reparametrizations with the same latent distribution; the paper says it expects an extension to non-factorized priors but does not prove one. The theorem does not say that structured data and suitable inductive biases cannot make disentanglement identifiable, and the experiments cover the considered methods, metrics and data sets, which the paper notes.

## Relations

The impossibility result is the negative side of [[Identifiability of learned representations]] and of [[Causal representation learning]]. Later work on identifiability with auxiliary variables builds on the same question, and [[scholkopf2021towards]] cites this paper when it says that recovering exogenous noise variables from observational data is ill-defined.
