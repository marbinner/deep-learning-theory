---
type: paper
title: "Computing Nonvacuous Generalization Bounds for Deep (Stochastic) Neural Networks with Many More Parameters than Training Data"
authors: [Gintare Karolina Dziugaite, Daniel M. Roy]
year: 2017
venue: "Conference on Uncertainty in Artificial Intelligence (UAI 2016, held 2017)"
arxiv: "1703.11008"
summary: Optimizes a PAC-Bayes bound to compute the first non-vacuous numerical generalization bounds for deep networks with more parameters than training data, and finds Rademacher bounds vacuous on SGD solutions.
review: draft
---

## What it shows

- Optimizes a PAC-Bayes bound over a distribution on the weights of a stochastic neural network and computes non-vacuous numerical upper bounds on its test error, for networks with millions of parameters trained on tens of thousands of examples; the bounds the paper computes are data-dependent and hold with probability $0.965$ over the choice of the training set and the draws from the learned stochastic neural network. See [[PAC-Bayes bound controls the test error of a randomized classifier]].
- In its experiments, the paper reports that the VC-dimension upper bounds indicate data-independent bounds are vacuous by several orders of magnitude, and that the number of parameters exceeding the training data implies, via lower bounds, that generalization cannot be explained in a data-independent way.
- Finds that state-of-the-art Rademacher error bounds for ReLU networks, which use the $\ell_1$ path norm, are vacuous when applied to solutions obtained by SGD on real networks and datasets, even with an optimized (optimistic) choice of the constant $L$.
- On a binary variant of MNIST, finds that SGD solutions lie near relatively large regions in weight space with low average empirical error, and reports PAC-Bayes bounds on the test error in the range $16$–$22\%$ across architectures, against Chernoff bounds on the test error based on held-out data consistently around $3\%$.

## Limits

The bounds are for a *stochastic* neural network whose weights are drawn from the learned distribution, not for the deterministic SGD solution itself, and the non-vacuous bounds are loose: they are several times the test error estimated on held-out data (approximately $0.03$). The experiments use small fully connected networks on a binary variant of MNIST, and the random-label experiment is a single architecture. The paper does not prove that the structure the bound exploits arises from SGD under natural conditions.
