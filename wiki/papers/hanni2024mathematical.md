---
type: paper
title: "Mathematical Models of Computation in Superposition"
authors: [Kaarel Hänni, Jake Mendel, Dmitry Vaintrob, Lawrence Chan]
year: 2024
venue: ICML 2024 Mechanistic Interpretability Workshop
arxiv: "2408.05451"
summary: Constructs single-layer and deep ReLU networks that compute all pairwise ANDs of sparse features, and then sparse Boolean circuits, with far fewer neurons than computed features.
review: draft
---

## What it shows

- Distinguishes three senses in which a feature is linearly represented, and defines the one it uses: features are linearly represented with interference at most a given error when a fixed read-off vector recovers each of them within that error on every input ([[Linear representation with bounded interference]]).
- Defines the universal AND circuit, which takes the conjunction of every pair of Boolean inputs, and proves that a one-layer ReLU network of width of order the square root of the number of inputs computes it on all $s$-sparse inputs, with the inputs themselves in superposition ([[A single-layer ReLU network computes all pairwise ANDs of sparse features in superposition]]).

> [!notation]
> - $s$ — the sparsity limit of the inputs: at most $s$ of the features are non-zero on any input (the source writes $s$ for this in every theorem cited in this note).

- Proves that a randomly initialised one-layer MLP that is wide enough already represents the universal AND circuit on sparse inputs, without training.
- Proves that deep networks of width of order the number of circuit inputs to the power two thirds times the sparsity squared, and depth twice the circuit's, emulate any sparse Boolean circuit of polynomial depth, on all but a negligible fraction of its sparse inputs.

## Limits

The results are asymptotic, are about Boolean features only, and require the features to be sparse. The paper says that it is open whether a significant fraction of the features of real networks are sparse, and that its choice of linear representation with bounded interference as the meaning of "computed" could need revision. The theorems are existence statements about a construction, not claims about what training finds.
