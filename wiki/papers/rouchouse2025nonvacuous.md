---
type: paper
title: "Non-Vacuous Generalization Bounds: Can Rescaling Invariances Help?"
authors: [Damien Rouchouse, Antoine Gonon, Rémi Gribonval, Benjamin Guedj]
year: 2025
arxiv: "2509.26149"
summary: Develops PAC-Bayes bounds in a lifted representation that collapses neuron-wise rescaling symmetries of ReLU networks, with a tractable deterministic-rescaling proxy.
review: draft
---

## What it shows

- Defines a measurable lift from weights to a representation satisfying that the network function factors through the lift, and proves a lifted version of McAllester's PAC-Bayes bound with the Kullback-Leibler divergence between the pushed-forward posterior and prior in place of the weight-space divergence (Proposition 1, Equation 7).
- Shows that the path-plus-sign lift collapses neuron-wise rescaling and that the lifted divergence is no larger than the divergence after stochastic or deterministic rescaling, which in turn is no larger than the raw weight-space divergence (Lemma 3 and the chain in Equation 9).
- Explains why exact lifted divergences for the path-plus-sign lift and the stochastic-rescaling infimum are generally intractable, because path products are non-Gaussian and dependent (Sections 5.1 and 5.2).
- Introduces the deterministic-rescaling infimum as a tractable proxy that upper-bounds the lifted divergence and is never worse than the raw divergence; for zero-mean Gaussian priors it reduces to a one-sided problem with a unique global minimizer, computed by block coordinate descent (Theorem 4, Section 5.3).
- On MNIST MLPs with 25 thousand to 1.5 million parameters and a CIFAR-10 CNN with about 5.2 million parameters, optimizing the deterministic rescaling typically halves the PAC-Bayes bound and turns some vacuous bounds into non-vacuous ones (Section 5.4, Figure 1).

## Limits

- The bound is a PAC-Bayes generalization bound in the lifted space; the experiments use one trained model per setting and compare bounds, not the correlation of a flatness measure with test error across optimizers or architectures.
- The lifted divergence and the stochastic-rescaling infimum remain computationally hard in general; the experiments use the deterministic-rescaling proxy, which is an upper bound on the lifted divergence.
- The paper does not claim that a rescaling-invariant flatness measure predicts test error; it treats rescaling invariance as a way to tighten a bound.
