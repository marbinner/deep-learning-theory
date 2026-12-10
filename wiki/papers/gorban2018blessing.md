---
type: paper
title: "Blessing of dimensionality: mathematical foundations of the statistical physics of data"
authors: ["A. N. Gorban", "I. Y. Tyukin"]
year: 2018
venue: "Philosophical Transactions of the Royal Society A, 376(2118), 20170237"
arxiv: "1801.03421"
doi: 10.1098/rsta.2017.0237
summary: A survey of measure concentration in high dimension, from the thin shell of the ball to near-orthogonality and stochastic separation, and of what these phenomena allow in machine learning.
review: draft
---

## What it shows

- The volume of a high-dimensional ball concentrates near its surface, and a rotationally symmetric distribution on the sphere has one-dimensional projections of width of order one over the square root of the dimension (Section 1).
- Lévy's lemma: a Lipschitz function on the unit sphere in $d$ dimensions deviates from its mean by more than a given amount with a probability that falls exponentially in $d$, where $d$ is the dimension (Section 1).
- Two independent random unit vectors are nearly orthogonal with high probability, with an explicit exponential bound (Section 2).
- Exponentially many pairwise nearly orthogonal vectors exist: $N$ random unit vectors are pairwise nearly orthogonal with probability above $1-\vartheta$ for $N$ below an explicit exponential bound (Proposition 2.1, Section 2).
- Stochastic separation theorems: random finite sets that are exponentially large in the dimension are linearly separable with high probability (Section 3).

> [!notation]
> - $N$ — the number of random vectors in the separation results.
> - $\vartheta$ — the failure probability in the bound on $N$.

## Limits

The paper is a survey and an essay on the mathematical foundations of statistical physics and machine learning. The concentration results are quoted from the literature it cites rather than proved there, and the separation theorems are stated for specific classes of distributions: equidistributions in a ball, a cube, ellipsoids, and product distributions with bounded support. The paper does not claim that natural data are of this kind; it says that the distributions have to be genuinely high-dimensional, and that some additional hypotheses about them are needed for a rigorous proof and are hard to check in advance (Section 4).
