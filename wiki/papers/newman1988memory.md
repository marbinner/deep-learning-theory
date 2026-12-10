---
type: paper
title: "Memory capacity in neural network models: Rigorous lower bounds"
authors: [Charles M. Newman]
year: 1988
venue: "Neural Networks 1(3), 223–238"
doi: 10.1016/0893-6080(88)90028-7
summary: Proves rigorous lower bounds on the number of patterns a Hopfield-type network can store, including the linear-capacity figure of the classical model with random patterns.
review: draft
---

## What it shows

- Proves a rigorous lower bound on the memory capacity of a Hopfield-type network of $N$ binary neurons with random patterns: the network can store a number of patterns of order $N$ while every stored pattern remains a fixed point of the dynamics with high probability.
- The bound is proved for a class of interaction functions that includes the classical outer-product weights, by a concentration argument on the energy landscape.

## Limits

- The theorem is a lower bound; the matching upper bound for the classical model came from [[mceliece1987capacity]] and the sharp constant $0.138$ from the replica calculation of the statistical physicists, which is not a proof.
- The paper does not treat the dense associative memories with polynomial or exponential interaction of [[krotov2016dense]]; its result is for the classical Hopfield model.

> [!notation]
> - $N$ — the number of neurons of the Hopfield-type network whose memory capacity is bounded from below.