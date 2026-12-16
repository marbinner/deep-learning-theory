---
type: paper
title: "Comment on \"Finite size scaling in Neural Networks\""
authors: ["Markus Schröder", "Rudolf Urbanczik"]
year: 1998
venue: "Physical Review Letters 80 (18) 4109"
arxiv: "cond-mat/9710178"
doi: 10.1103/PhysRevLett.80.4109
summary: "A comment on Nadler and Fink (1997): finite-size scaling cannot extrapolate the storage capacity from systems of 30 inputs or fewer, and measurements up to 42 inputs put the committee machine's capacity above 0.810."
review: draft
---

## What it shows

The source writes the number of inputs `N`, the load `alpha` and the fraction of storable pattern sets `P(alpha, N)`, as [[nadler1997finitesize]] does.

> [!notation]
> - $N$ — the number of input neurons of the network. Here $N$ is an input count, not a width.
> - $\alpha$ — the load: the number of stored patterns per input neuron.
> - $P(\alpha, N)$ — the fraction of pattern sets of relative size $\alpha$ that a network of $N$ inputs can store.

- The comment shows that the finite-size scaling of Nadler and Fink ([[nadler1997finitesize]]) cannot be used to extrapolate to large systems from the sizes they considered: at fixed $\alpha$ the storable-pattern fraction $P(\alpha,N)$ is not monotone in $N$ at $N \leq 30$, so the scaling assumption fails there.
- At $\alpha = 0.810$ the fraction still increases with the system size, which the authors read as evidence that the capacity is above $0.810$, "hardly compatible with the estimate of Nadler and Fink".
- A pruned search tree, guided by the simplex algorithm for continuous couplings, decides the loading problem for binary couplings at about $2^{N/3}$ time, which let them measure $P(\alpha,N)$ accurately up to $N = 42$ with at least $3\times 10^4$ trials per point.

## Limits

- A comment on one work: it shows the extrapolation from small systems was premature, but offers no scaling law of its own for the width of the crossover.

## Where it appears

- The comment brackets [[nadler1997finitesize]]: one measures a scaling exponent from small systems, the other shows the extrapolation from those sizes is unfounded.
