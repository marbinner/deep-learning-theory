---
type: paper
title: "On the Complexity of Neural Computation in Superposition"
authors: [Micah Adler, Nir Shavit]
year: 2024
venue: "arXiv preprint, 2024"
arxiv: "2409.15318"
summary: Proves lower bounds on the parameters and neurons needed to compute many features in superposition, and gives a nearly matching construction for pairwise ANDs and permutations.
review: draft
---

## What it shows

- Defines a layer to compute in superposition when it has fewer neurons than the features it computes, and studies the number of neurons and parameters needed to compute a set of Boolean formulas on sparse inputs ([[Computation in superposition (definition)]]).
- Proves that an algorithm whose behaviour is fixed by a parameter string, and which computes many pairwise ANDs of Boolean variables correctly on all but a small fraction of the inputs, needs a parameter description whose length grows with the number of ANDs times its logarithm; for a network with square weight matrices and a constant number of bits per parameter this implies a number of neurons that grows as the square root of that product ([[Computing features in superposition needs a parameter description that grows with the number of features]]).
- Gives an explicit network for the same task with a number of neurons of order the square root of the number of ANDs times its logarithm, so the bound is nearly tight.
- Observes that passive representation can store exponentially many features in the number of neurons, so there is an exponential gap between representing features and computing with them.

## Limits

The bounds are for Boolean features, strong sparsity, and ordered outputs; the paper says its sharpest lower bounds may overstate the constraints for unordered tasks. The lower bound is information-theoretic and assumes a constant number of bits per parameter for the bound on neurons.
