---
type: paper
title: "The Generalization Error of Random Features Regression: Precise Asymptotics and the Double Descent Curve"
authors: [Song Mei, Andrea Montanari]
year: 2022
venue: Communications on Pure and Applied Mathematics 75(4), 667–766
arxiv: "1908.05355"
doi: 10.1002/cpa.22008
summary: Derives the exact asymptotic test error of random features ridge regression when features, samples and dimension grow in proportion.
review: draft
---

## What it shows

- Considers learning a function on the $d$-dimensional sphere from $n$ samples by ridge regression on $m$ random features, which is a two-layer network with random first-layer weights (the [[random features model]]).
- Computes the precise asymptotics of the test error in the limit $m, n, d \to \infty$ with $m/d$ and $n/d$ fixed.
- The authors describe the result as the first analytically tractable model that captures all the features of [[double descent]] without assuming an ad hoc misspecification structure.

## Limits

The first layer is kept constant, so the network does not learn its features.
