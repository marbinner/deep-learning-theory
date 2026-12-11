---
type: paper
title: "Deep learning and the renormalization group"
authors: [Cédric Bény]
year: 2013
venue: "arXiv preprint"
arxiv: "1301.3124"
summary: Converts the multiscale entanglement renormalization ansatz into a hierarchical generative model of a classical distribution, and describes how to learn it scale by scale.
review: draft
---

## What it shows

- Compares the renormalization group with deep learning, taking depth as the scale parameter, and reviews the multiscale entanglement renormalization ansatz (MERA) as a variational ansatz built from local maps (Sections 1 and 2).
- Defines a classical analogue of MERA, the correlation renormalization ansatz (CORA): a distribution on a lattice is generated from a fiducial state on the coarsest lattice by a composition of local stochastic maps, one per scale, with a number of variational parameters linear in the number of sites and a number of scales logarithmic in it (Section 2).
- States that the causal structure of the maps makes a marginal over any fixed number of sites computable explicitly, without sampling, in a time exponential in that number and logarithmic in the number of sites of the lattice (Section 3, Figure 3).
- Describes learning the maps scale by scale from samples, comparing the data with marginals over short-range correlations and obtaining coarse-grained data at the next scale by the Bayesian inverse of the map (Sections 3 and 3.1).
- Notes that the premise that the distribution is characterized by local correlations is what makes the scheme efficient, and that the ansatz can represent states whose long-range correlations are not determined by their short-range ones (Section 3.1).

## Limits

- The paper proposes the construction and the learning procedure; it reports no trained CORA, no experiment and no numerical result.
- The cost of a marginal is exponential in the number of sites of the marginal, and the scheme assumes a lattice and a chosen block partition.
- The argument is made for classical probability distributions on a lattice; the quantum MERA is reviewed as motivation, not proved equivalent to the classical case.
