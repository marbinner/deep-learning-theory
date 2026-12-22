---
type: paper
title: "Geometry of the Loss Landscape in Overparameterized Neural Networks: Symmetries and Invariances"
authors: [Berfin Şimşek, François Ged, Arthur Jacot, Francesco Spadaro, Clément Hongler, Wulfram Gerstner, Johanni Brea]
year: 2021
venue: "International Conference on Machine Learning (ICML) 2021"
arxiv: "2105.12221"
summary: "Studies the critical points that the exchange of hidden units generates, and shows that one extra unit per layer connects all permuted copies of an isolated minimum."
review: draft
---

## What it shows

- If a network of minimal widths reaches zero loss at isolated points that are permutations of one another, one extra unit in each layer is enough to connect all of them into one manifold (abstract).
- Lemma 2.1: for a loss that is unchanged by exchanging units, a gradient flow that starts with some units equal keeps them equal. A flow that starts outside all sets of equal units does not reach any of them in finite time.
- Remark 2.1: the flow can still reach such a set in infinite time, at a critical point on it that is attractive in some of the directions across it.

## Limits

- Lemma 2.1 gives no rate and does not say when a flow comes closer to the set.
- The connection of the minima is shown for isolated minima of a network of minimal widths.
