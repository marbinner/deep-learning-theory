---
type: paper
title: "Neural networks and physical systems with emergent collective computational abilities"
authors: [John J. Hopfield]
year: 1982
venue: "Proceedings of the National Academy of Sciences 79(8), 2554–2558"
doi: 10.1073/pnas.79.8.2554
summary: "Introduces the associative memory network now named after Hopfield: neurons with binary states, symmetric weights, an energy that decreases under asynchronous updates, and storage capacity that grows linearly with the number of neurons."
review: draft
---

## What it shows

- Defines a network of $N$ neurons with binary states and a symmetric weight matrix $J_{ij} = J_{ji}$ with zero diagonal, whose dynamics lower the energy $E = -\frac{1}{2}\sum_{i,j} J_{ij} s_i s_j$ under asynchronous updates, so that the network settles into local minima of the energy.
- Gives the weight rule $J_{ij} = \frac{1}{N}\sum_{\mu} \xi_i^\mu \xi_j^\mu$ that stores $P$ patterns, and reports by an argument based on spin-glass calculations that the number of storable patterns grows linearly with $N$, for patterns with random components.
- Proposes the network as a model of error-correcting memory in physical systems, with the local minima of the energy as the stored memories and the dynamics as a search for the minimum closest to the presented state.

## Limits

- The capacity figure is heuristic, from a spin-glass calculation of the same author, and the paper's own analysis is of a simplified model; the rigorous statements about the classical model came later (see [[demircigil2017model]] and [[krotov2016dense]]).
- The paper stores patterns with binary or graded components; the retrieval error and the correction of corrupted patterns are demonstrated by simulation rather than proved for the full model.

> [!notation]
> - $N$ — the number of neurons of a network.
> - $M$ — the number of stored patterns of a network.
> - $P$ — the number of patterns the network stores, as in the capacity statement of [[hopfield1982]].
> - $s_i$ — the state of neuron $i$ of a network with binary states: $+1$ or $-1$.
> - $J_{ij}$ — the weight between neurons $i$ and $j$ of a classical Hopfield network.
> - $E$ — the energy of a network: the function that the dynamics of the states decreases.
> - $\xi^\mu_i$ — the $i$th component of stored pattern $\mu$: the state of the pattern at neuron $i$, which shapes the weights through $J_{ij} = \frac{1}{N}\sum_\mu \xi_i^\mu \xi_j^\mu$.
> - $\mu$ — an index over the stored patterns.