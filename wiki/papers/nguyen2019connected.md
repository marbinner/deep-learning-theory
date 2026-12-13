---
type: paper
title: "On Connected Sublevel Sets in Deep Learning"
authors: [Quynh Nguyen]
year: 2019
venue: "International Conference on Machine Learning (ICML) 2019"
arxiv: "1901.07417"
summary: Proves that every sublevel set of a convex training loss is connected for deep fully connected networks whose first hidden layer has twice as many units as training examples, with a strictly monotonic activation onto the real line.
review: draft
---

## What it shows

- The setting: fully connected networks with a strictly monotonic activation that maps onto the whole real line, such as Leaky-ReLU (its Assumption 2.1). The activation is not a linear combination of finitely many of its own shifts, which holds for every continuous piecewise linear activation with at least two pieces (its Assumption 2.2 and Lemma 2.3). The training inputs are distinct, and the loss is convex in the output of the network.
- If the training inputs are linearly independent and the widths strictly decrease from the first hidden layer to the output, every sublevel set of the training loss is connected (its Theorem 3.2).
- If one hidden layer has at least as many units as there are training examples, and the layers above it strictly decrease in width, the loss has no bad local valleys (its Theorem 4.2).
- If the first hidden layer has at least twice as many units as there are training examples, and the layers above it strictly decrease in width, every sublevel set of the loss is connected and every connected component of every level set is unbounded (its Theorem 5.1). So all global minima, when they exist, lie in one connected valley.

## Limits

Assumption 2.1 excludes the ReLU, whose range is not the whole real line. The width condition of Theorem 5.1 is on one layer and is proportional to the number of training examples. [[nguyen2021note]] lowers it to that number plus one, and shows that for two-layer networks it cannot be lowered further in general.
