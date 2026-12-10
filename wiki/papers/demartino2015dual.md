---
type: paper
title: "The dual of the space of interactions in neural network models"
authors: ["Daniele De Martino"]
year: 2016
venue: "International Journal of Modern Physics C 27, 1650067"
arxiv: "1505.02963"
doi: "10.1142/S0129183116500674"
summary: "A dual view of the Gardner problem of finding interactions and fields that stabilise given patterns: a Gordan-theorem dual system certifies infeasibility by mutually unstable pattern sets, with replica-symmetric ensemble calculations."
review: draft
---

## What it shows

- The problem it studies is the Gardner problem: given patterns $\xi_{\mu i} = \pm 1$, find interactions $J_{ij}$ and fields $h_i$ such that every pattern is stable, a system of linear inequalities for the $J_{ij}$ and $h_i$ (Section 1). The paper addresses it from a dual perspective: by the Gordan theorem, the system has a solution if and only if a dual integer linear system has none, and solutions of the dual system are sets of mutually unstable patterns that certify infeasibility (Sections 1, 2.1).
- Relaxational algorithms converge to a solution when one exists; when they do not converge, the dual system's solutions point at the conflicting patterns, which can be found by simulated annealing and removed (Section 2.2).
- On real spiking-neuron data ($M = 31$ patterns, $N = 15$ neurons) the relaxational algorithm does not converge, the conflicting patterns are identified and removed, and the space of interactions is then sampled uniformly by hit-and-run after ellipsoidal rounding (Section 2.3).
- In a simple integer setting, replica-symmetric ensemble calculations show that the emergence of a phase dominated by unstable patterns can be triggered in a discontinuous way (Section 2.4, Section 3).

## Limits

- The calculations of Section 2.4 are replica-symmetric and performed on a simple integer linear system, not on the full Gardner problem; the paper proposes stability analysis, finite-temperature calculations and general integer variables as future work (Section 3).
- The paper does not compute a storage-capacity value; its contribution is the dual certificate of infeasibility and the sampling of the space of interactions.

> [!notation]
> - $N$ — the number of neurons of the source; the wiki writes it $d$.
> - $M$ — the number of patterns of the source; the wiki writes it $n$.
> - $\xi_{\mu i}$ — the $i$th component of pattern $\mu$ of the source.
> - $\mu$ — an index over the patterns of the source.
> - $J_{ij}$ — the interaction between neurons $i$ and $j$ of the source.
> - $h_i$ — the field of neuron $i$ of the source.