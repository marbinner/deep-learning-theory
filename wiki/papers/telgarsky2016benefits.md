---
type: paper
title: "Benefits of depth in neural networks"
authors: [Matus Telgarsky]
year: 2016
venue: 29th Annual Conference on Learning Theory, PMLR 49:1517–1539
arxiv: "1602.04485"
url: https://proceedings.mlr.press/v49/telgarsky16.html
summary: Proves that for every depth there is a ReLU network of that depth and constant width that no network with a much smaller depth approximates, unless its width is exponential.
review: draft
---

> [!notation]
> - $\delta$ — the failure probability of the bound.

## What it shows

- A depth hierarchy for ReLU networks: for every positive integer $k$ there is a function computed by a network with $\Theta(k^3)$ layers, $\Theta(1)$ nodes per layer and $\Theta(1)$ distinct parameters that no network with $O(k)$ layers approximates in $L^1$ on the cube to better than a constant, unless it has $\Omega(2^k)$ nodes (Theorem 1, and the summary in Section 1).
- The separation holds for a class of gates that the paper calls semi-algebraic, which includes ReLU, maximization, indicator and piecewise-polynomial gates, and for linear combinations of decision trees, so it separates depth for convolutional networks with ReLU and max gates, sum-product networks and boosted decision trees as well (Theorem 1 and Lemma 6).
- The mechanism: a few compositions of a triangle wave give a function with exponentially many oscillations, while a network with few layers has a number of oscillations that grows only polynomially in its width (Lemmas 8, 14 and 17, Corollary 15).
- A limitation of depth in the other direction: a network with few layers and few parameters realizes few labellings, so on random labels it errs on at least a quarter of them, with probability at least $1-\delta$ once the number of points is large enough, with a bound from the VC dimension of semi-algebraic networks (Theorem 2, Lemma 3).

## Limits

The separating functions are constructed, not natural, and their Lipschitz constant grows exponentially with the depth of the deep network. The result is about which functions a network can represent; it says nothing about which functions training finds. The depth of the deep network is cubic in the depth of the shallow one, so the separation is between $k$ and a depth of order $k^3$, not between $k$ and $k+1$.
