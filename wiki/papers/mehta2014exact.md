---
type: paper
title: "An exact mapping between the Variational Renormalization Group and Deep Learning"
authors: [Pankaj Mehta, David J. Schwab]
year: 2014
venue: "arXiv preprint"
arxiv: "1410.3831"
summary: Constructs an exact mapping between Kadanoff's variational renormalization group and deep networks of restricted Boltzmann machines, and trains one on the two-dimensional Ising model.
review: draft
---

## What it shows

- The variational renormalization-group transformation of Kadanoff and the energy of a restricted Boltzmann machine are related by an equation that sets the transformation to minus the energy plus the Hamiltonian of the data distribution; the mapping between the two schemes is one-to-one, and the coarse-grained Hamiltonian of the hidden spins is the Hamiltonian of the hidden layer of the machine (Section III, Eqs. (18)–(21)).
- The correspondence does not use the explicit form of the energy and therefore holds for any Boltzmann machine (Section III).
- For the one-dimensional nearest-neighbour Ising model, decimating every other spin gives a coupling recursion in which the hyperbolic tangent of the new coupling is the square of the hyperbolic tangent of the old one, and a deep network with one layer per decimation implements the transformation exactly (Section IV.1, Eq. (24)).
- A four-layer restricted-Boltzmann-machine network with 1600, 400, 100 and 25 binary units, trained on 40 by 40 samples of the two-dimensional Ising model just above its critical temperature, develops local receptive fields whose characteristic size grows with the layer, and its top layer of 25 spins reconstructs the macroscopic features of samples at a compression ratio of 64 (Section IV.2, Figure 3).
- The authors suggest that deep learning may be implementing a generalized renormalization-group-like scheme to learn relevant features from structured data (Section V).

## Limits

- The exact mapping is between variational renormalization and Boltzmann machines on binary spins; the paper states it for that class and does not extend it to networks whose units are not binary or whose energy is not that of a Boltzmann machine.
- The one-dimensional construction contains no information about the half of the visible spins that do not couple to the hidden layer (Section IV.1).
- The two-dimensional evidence is qualitative: receptive fields and reconstructions are shown in figures for one trained network, and no renormalization-group flow of the couplings is measured. The paper reports 20,000 samples in Section IV.2 and 40,000 in Appendix A.
