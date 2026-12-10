---
type: paper
title: "The capacity of the Hopfield associative memory"
authors: [R. J. McEliece, E. C. Posner, E. R. Rodemich, S. S. Venkatesh]
year: 1987
venue: "IEEE Transactions on Information Theory 33(4), 461–482"
doi: 10.1109/TIT.1987.1057328
summary: 'Gives rigorous upper bounds on the number of patterns the classical Hopfield associative memory can store, showing the capacity is of order $N/\log N$ when every pattern must be a fixed point, and of order $N$ when errors are tolerated.'
review: draft
---

## What it shows

- Proves rigorous upper bounds on the storage capacity of the classical Hopfield model with random binary patterns: when every stored pattern must be a fixed point of the dynamics, the capacity is at most of order $N/\log N$; when a small fraction of the neurons may err, at most of order $N$.
- The bounds hold for the classical outer-product weights and the sign update rule, with patterns drawn uniformly at random.

## Limits

- The paper proves upper bounds; the matching lower bounds of order $N$ come from [[newman1988memory]], and the sharp constant $0.138$ from the replica calculation of the statistical physicists, which is not a proof.
- The bounds are for the classical model, not for the dense associative memories of [[krotov2016dense]] with polynomial or exponential interaction.

> [!notation]
> - $N$ — the number of neurons of the classical Hopfield associative memory whose capacity is bounded.