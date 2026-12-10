---
type: paper
title: "On the Expressive Power of Deep Neural Networks"
authors: [Maithra Raghu, Ben Poole, Jon Kleinberg, Surya Ganguli, Jascha Sohl-Dickstein]
year: 2017
venue: "International Conference on Machine Learning, PMLR 70:2847-2854"
arxiv: "1606.05336"
summary: Measures expressivity by the trajectory length and the number of activation patterns along one-dimensional paths, proves an asymptotically tight bound on activation patterns, and finds trained networks more sensitive to early-layer weights.
review: draft
---

## What it shows

- An upper bound on the number of activation patterns of a fully connected network with $n$ hidden layers of width $k$ and input dimension $m$, of order $k^{mn}$ for ReLU, matched asymptotically by the construction of Montúfar et al. (2014).
- The trajectory length of a network grows exponentially with its depth, with the width appearing only as a base of the exponent; the growth regime depends on the initialization scale (Theorem 3).
- Trained networks are more sensitive to their lower-layer weights than to their upper-layer ones, and trajectory regularization is a simpler alternative to batch normalization.

## Limits

The upper bound is on the number of activation patterns over the whole input space, not on the number of linear regions along a path; the two are related but not the same. The exponential growth with depth is for random weights, and the bound is tight in the limits of large weight scale $\sigma_w$ and width $k$.