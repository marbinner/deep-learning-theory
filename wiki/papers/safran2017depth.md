---
type: paper
title: "Depth-width tradeoffs in approximating natural functions with neural networks"
authors: [Itay Safran, Ohad Shamir]
year: 2017
venue: Proceedings of the 34th International Conference on Machine Learning, PMLR 70:2979–2987
arxiv: "1610.09887"
url: https://proceedings.mlr.press/v70/safran17a.html
summary: Proves that the indicator of a ball or an ellipsoid is approximated by a small three-layer network but needs exponentially many units at depth two, and reports an experiment in which depth beats width on that task.
review: draft
---

## What it shows

- The indicator of an ellipsoid in $\mathbb{R}^d$ cannot be approximated to accuracy better than of order one over the fourth power of the dimension, in $L_2$ under some distribution, by any two-layer network whose width is exponential in the dimension, for every ellipsoid and every activation that meets the two conditions of Eldan and Shamir (Theorem 1).
- The same indicator is approximated to any accuracy by a three-layer network whose width is of order the square of the dimension over the square root of the accuracy, times constants that depend on the activation and on the distribution (Theorem 2), so the separation is between polynomial and exponential width for one natural target.
- A separation for radial piecewise-linear targets in the $\ell_1$ norm, which a three-layer ReLU network represents exactly and a two-layer ReLU network needs width growing like the inverse accuracy, or exponentially in the dimension, whichever is smaller, to approximate (Theorem 3).
- A separation for smooth non-linear targets, which a ReLU network of depth and width polynomial in the logarithm of the inverse accuracy approximates, while a constant-depth ReLU network needs width at least a polynomial in the inverse accuracy (Theorem 4 and Theorem 6, combined in Corollary 1).
- An experiment on the unit ball in $d = 100$: a three-layer network of about ten thousand parameters reaches a lower validation error than two-layer networks of up to about eighty thousand, and doubling the width of the two-layer networks gives diminishing returns (Section 3.1).

## Limits

The lower bound for the ellipsoid is a reduction from the main result of Eldan and Shamir, so it inherits its high-dimensional asymptotics and the constants of that result. The accuracy it rules out, of order $1/d^4$, is small and shrinks with the dimension. The experiment is one target, one data distribution and one optimizer setting. All of the results are about approximation; the experiment is the only evidence about training.
