---
type: paper
title: "Towards quantifying information flows: relative entropy in deep neural networks and the renormalization group"
authors: [Johanna Erdmenger, Kevin T. Grosvenor, Ro Jefferson]
year: 2022
venue: "SciPost Physics 12, 041"
arxiv: "2107.06898"
doi: 10.21468/SciPostPhys.12.1.041
summary: Computes the Kullback-Leibler divergence between the distribution at a layer of a deep network and the input, for the decimation renormalization group of the Ising model and a random network, and finds the same monotone increase with depth.
review: draft
---

## What it shows

- The Kullback-Leibler divergence between the input distribution and the distribution at a later layer increases monotonically with the number of steps in both the decimation renormalization group of the one- and two-dimensional Ising models and a feedforward random network of arbitrary depth, approaching a parameter-dependent asymptotic value; the behaviour is qualitatively identical in the two systems (Sections 2, 3 and 4).
- For the Ising models the increase confirms the connection between relative entropy and the monotonicity stated by the c-theorem, once the reduction of the number of degrees of freedom under decimation is accounted for (Section 2).
- The asymptotic value of the divergence depends on the couplings of the spin system and on the variance of the Gaussian weight distribution of the network; for the Ising models it is bounded by the entropy of the infinite-temperature limit, and the relative entropy is insensitive to the phase structure of either system, so it does not locate the critical point (Sections 2, 3 and 4).
- After training on MNIST and CIFAR-10, the asymptotic value of the divergence increases with no qualitative change in the shape of the curve; the increase is relatively small and roughly constant for MNIST, larger and more varied for CIFAR-10 (Section 4).

## Limits

- The neural network is fully connected with tanh activations and weights and biases drawn i.i.d. from fixed Gaussians at initialization; no optimization, normalization or architecture beyond that is studied (Section 3).
- The computation for the two-dimensional Ising model is an approximation that breaks down at strong coupling, where the divergence becomes non-monotonic and unphysical (Section 2).
- The divergence is computed in the large-width limit in which each layer is described by a Gaussian, so it probes only the collective behaviour of a layer and not the correlations of individual neurons (Section 4).