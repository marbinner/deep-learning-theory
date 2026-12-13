---
type: paper
title: "A Note on Connectivity of Sublevel Sets in Deep Learning"
authors: [Quynh Nguyen]
year: 2021
venue: "arXiv preprint"
arxiv: "2101.08576"
summary: Shows that a first hidden layer one unit wider than the number of training examples makes every sublevel set of the training loss connected, and that with one unit less a two-layer network can have disconnected global minima.
review: draft
---

## What it shows

- Under the assumptions of [[nguyen2019connected]] (an activation that is strictly monotonic onto the real line and not a combination of its own shifts, distinct training inputs, a loss convex in the output), the 2019 paper needed a first hidden layer of twice the number of training examples. With a first hidden layer of at least the number of training examples plus one, and strictly decreasing widths above it, every sublevel set of the training loss is connected, and every connected component of every level set is unbounded (its Theorem 3.1).
- The width condition cannot be lowered for two-layer networks in general. Take a hidden layer no wider than the number of training examples, as many examples as hidden units whose label vectors are linearly independent, and a network that can fit the training data exactly. Then the set of global minima is disconnected (its Theorem 4.1). The proof exchanges two hidden units: the determinant of the matrix of hidden activations on those examples changes sign, and it cannot vanish at a global minimum.

## Limits

The negative result needs label vectors of dimension at least the width, so a network with several outputs, and data that the network fits exactly. It is about the set of global minima, and it is shown for two-layer networks only. The paper is a short note on arXiv, and the arXiv page names no journal or conference.
