---
type: paper
title: "Exact marginal prior distributions of finite Bayesian neural networks"
authors: [Jacob A. Zavatone-Veth, Cengiz Pehlevan]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (2021)"
arxiv: "2104.11734"
summary: Derives exact closed-form marginal prior distributions of the output preactivations of finite fully connected feedforward Bayesian neural networks with Gaussian weights, for deep linear and deep ReLU networks of any depth and width.
review: draft
---

## What it shows

- Gives exact formulas for the marginal prior over the output preactivations, at a single input example, of a finite fully connected feedforward network with i.i.d. Gaussian weights and no biases (Section 3, Eqs. (13)-(14)): the Meijer-G function for a deep linear network of any depth and widths.
- Shows that the prior of a finite deep ReLU network is a mixture of the priors of linear networks of smaller widths, indexed by the numbers of active units in each hidden layer, plus a Dirac mass at the origin (Section 3.3, Eq. (16)).
- Computes the moments of the output preactivation norm for linear and ReLU networks (Section 4.1, Eqs. (17)-(18)), and derives the sub-Weibull tail bound with optimal tail parameter half the depth reported by Vladimirova et al. as a corollary (Section 4.2).
- Derives the large-width Edgeworth expansion of the prior, recovering the leading finite-width corrections of Antognini and Yaida, and shows that every finite order of the expansion is sub-Gaussian and so cannot capture the heavy tails of the true finite-width prior (Section 4.3, Eq. (21)).

## Limits

- The results are for the marginal prior at a single input example of a fully connected feedforward network with no bias terms; the paper's Conclusion says that, the approach relying on rotational invariance, extension to biases and to the joint prior over the outputs of several inputs is left to future work.
- The setting is linear and ReLU activations of the hidden layers; the output activation is left unconstrained.
- The heavy tails are a property of the prior at initialization; the paper does not compute function-space posteriors and does not connect tail behaviour to generalization, leaving that to future work (Section 5).
