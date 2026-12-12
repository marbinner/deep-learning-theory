---
type: paper
title: "The staircase property: How hierarchical structure can guide deep learning"
authors: [Emmanuel Abbe, Enric Boix-Adsera, Matthew Brennan, Guy Bresler, Dheeraj Nagaraj]
year: 2021
venue: "NeurIPS 2021"
arxiv: "2108.10573"
summary: "Introduces the staircase property for Boolean functions and proves that regular networks trained layerwise by stochastic coordinate descent learn such functions in polynomial time."
review: draft
---

## What it shows

- Defines the $[1/M,M]$-staircase property for a function $g : \{-1,+1\}^d \to \mathbb{R}$: every non-zero Fourier coefficient lies in $[1/M,M]$, and every non-zero coefficient of degree at least two has a non-zero coefficient on a subset of one fewer variable (Definition 1.1). A function satisfying it is an $s$-sparse polynomial when it has at most $s$ non-zero coefficients.

> [!notation]
> - $M$ — the bound on the absolute value of the non-zero Fourier coefficients of the target.
> - $s$ — the number of non-zero Fourier coefficients of the target.
> - $g$ — the target function on the Boolean cube. Here $g$ is the target, not the link of a single-index model.
> - $\varepsilon$ — the accuracy that the trained network reaches.
> - $\delta$ — the probability with which the guarantee may fail.
> - $\chi_J$ — the Fourier monomial on the set $J$ of coordinates.
> - $J$ — a set of coordinates; $\chi_J(x) = \prod_{j \in J} x_j$.

- Proves that for an unknown $s$-sparse polynomial satisfying the $[1/M,M]$-staircase property, a regular sparse network with a quadratic activation, trained layerwise by stochastic coordinate descent, reaches population loss at most $\varepsilon$ in time and samples polynomial in $d$, $s$, $M$, $1/\varepsilon$ and $1/\delta$ (Theorem 2.2).
- Reports experiments with a five-layer ReLU ResNet of width $40$ on $d = 30$ inputs: the same network learns the vanilla staircase $S_{10}$ to vanishing error and does not learn the degree-ten monomial $\chi_{1:10}$ to any non-trivial error, and the Fourier coefficients of the staircase are learned in order of increasing degree (Figure 2).
- Defines a more general notion of hierarchical functions in Section 3, beyond the Boolean cube and beyond increasing chains, and observes that it contains biased sparse parities and smoothed decision trees as special cases.

## Limits

- The proved result is for one architecture and one algorithm: a sparse network with a quadratic activation and a random topology, trained layer by layer with stochastic coordinate descent and perturbations, not end-to-end SGD on a dense network.
- The theorem needs every non-zero coefficient to have absolute value in $[1/M,M]$, so it does not cover targets with arbitrarily small or arbitrarily large non-zero Fourier coefficients.
- The experiments are on $d = 30$ inputs and degree $10$; the paper does not prove the behaviour it measures for the ResNet.
- The paper says its architecture and training are not common in practice (Section 4), and it conjectures, without proof, that end-to-end training would avoid its technical difficulties (Section 2.5).