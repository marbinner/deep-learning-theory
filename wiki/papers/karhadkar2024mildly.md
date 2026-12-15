---
type: paper
title: "Mildly Overparameterized ReLU Networks Have a Favorable Loss Landscape"
authors: [Kedar Karhadkar, Michael Murray, Hanna Tseran, Guido Montúfar]
year: 2024
venue: "Transactions on Machine Learning Research (TMLR), June 2024"
arxiv: "2305.19510"
url: "https://openreview.net/forum?id=10WARaIwFn"
summary: "For a two-layer ReLU network on the squared error, mild overparameterization of the width leaves all but an epsilon fraction of activation regions without bad local minima, for almost all datasets."
review: draft
---

## What it shows

- Studies the squared-error loss of a shallow or deep ReLU network whose second-layer weights $v$ are free, over a finite input dataset $(X, y)$ with no assumption on the data distribution; the training set has $n$ points, the input dimension is $d_0$ and the hidden widths are $d_l$ (Section 3).
- Theorem 5: for a two-layer network with a free readout, if $d_0 d_1 \ge n$ and $d_1 = \Omega(\log(n / (\varepsilon d_0)))$, then for generic datasets — all datasets outside a proper algebraic subset, a set of full Lebesgue measure — in all but at most $\lceil \varepsilon 2^{nd_1} \rceil$ activation regions, every differentiable critical point of the loss with nonzero readout entries is a global minimum; the proof shows that the Jacobian of the parameterization map has full rank on most activation patterns, by random-matrix results on binary matrices.
- Corollary 7: when $d \ge n$ and the data is in general position, all but an $\varepsilon$ fraction of the *non-empty* activation regions contain only zero-loss global minima, so most non-empty regions have no bad local minima at all.
- Theorem 10: for one-dimensional input data $d_0 = 1$ with biases, if the data points are distinct and $d_1 \ge 2n \log(n/\varepsilon)$, then all but at most an $\varepsilon$ fraction of non-empty activation regions have a full-rank Jacobian and every differentiable critical point with nonzero readout entries is a global minimum; Theorem 12 adds that those regions contain an affine set of global minima of codimension $n$, and Theorem 13 excludes the non-differentiable boundary minima.
- The results are count- and volume-based statements about the regions of parameter space: most activation regions, by number and (with anti-concentration assumptions, Proposition 15 and Theorem 17) by volume, have a favorable landscape, and the paper confirms the phase transition experimentally.

> [!notation]
> - $\varepsilon$ — the fraction of activation regions that the statements bound, as the source writes it; a parameter of the statement and not of the network.
> - $v$ — the readout of the network, the vector of second-layer weights, as the source writes it; the source's Lemma 4 shows that the rank of the Jacobian of the parameterization does not depend on its values, as long as every entry is nonzero.

## Limits

The statements are about the empirical squared-error loss on a finite generic dataset, not about the expected loss over a distribution as in Safran & Shamir (2018): the source says explicitly that, unlike Safran & Shamir, it does not assume any particular distribution on its datasets, and its results hold for almost all datasets (Section 1.2). "Most" is at least an $\varepsilon$ fraction of regions, so the theorems do not rule out bad local minima in the remaining regions; the paper's experiments find the phase transition from full-rank to rank-deficient Jacobians as overparameterization varies. The results concern the loss surface and not any training algorithm, and the depth of the network is free (Theorem 14), while the conjecture of [[Mild over-parameterization removes spurious local minima in two-layer ReLU networks]] is about a two-layer network trained on the population loss.