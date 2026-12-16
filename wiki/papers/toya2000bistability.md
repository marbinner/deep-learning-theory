---
type: paper
title: "Bistability of mixed states in a neural network storing hierarchical patterns"
authors: [Kaname Toya, Kunihiko Fukushima, Yoshiyuki Kabashima, Masato Okada]
year: 2000
venue: "Journal of Physics A: Mathematical and General 33(14), 2725–2737"
arxiv: "cond-mat/9909276"
doi: "10.1088/0305-4470/33/14/308"
summary: Shows by statistical mechanics and simulation that two symmetric mixed states are bistable in the retrieval phase of a Hopfield network storing hierarchical patterns.
review: draft
---

## What it shows

- Defines a recurrent network with synchronous dynamics and Hebbian outer-product couplings storing two-stage hierarchically correlated binary patterns, generated from latent ancestors with correlation parameter between zero and one, and parameterized by the loading rate and the number of descendants per cluster.
- Extends the self-consistent signal-to-noise analysis to structured correlated patterns and obtains order-parameter equations for equilibrium states, including symmetric mixed states that have uniform overlaps with an odd number of patterns in one cluster.
- Finds that two symmetric mixed states coexist over a region of the retrieval phase, forming a triangular bistable region whose coexistence persists for different cluster sizes and is confirmed by computer simulations showing hysteresis.
- Finds that the bistability of mixed states also occurs in a model where only the condensed cluster is stored hierarchically and all other patterns are independent, but does not occur when the uncondensed patterns contribute a spin-glass-like noise term, and attributes the bistability to the coupling between susceptibility and cross-talk noise.

## Limits

- The order-parameter analysis assumes the stability of equilibrium states and uses the Maxwell rule, while the coexistence and hysteresis are supported by numerical solutions and finite-network simulations rather than a rigorous proof.
- The model treats a two-stage hierarchy with Hebbian outer-product couplings and synchronous dynamics, and the simulations are at finite sizes with parameter choices reported in the paper.
- The paper does not derive a general capacity formula for retrieving individual descendant patterns across all loading rates; it establishes the coexistence of mixed states in the retrieval phase and its dependence on the noise structure.
