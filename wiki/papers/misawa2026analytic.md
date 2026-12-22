---
type: paper
title: "Analytic Origin of Green-Function Compression in the Intermediate Representation"
authors: ["Takahiro Misawa"]
year: 2026
venue: "arXiv preprint"
arxiv: "2605.24814"
summary: "Derives how many singular values of a Laplace transform on a bounded interval are above a threshold: a number that grows like the logarithm of the length times the logarithm of the accuracy."
review: draft
---

## What it shows

- The paper is about Green functions of quantum systems at low temperature. Their kernel is reduced to a Laplace transform on a bounded interval, and then to a convolution with the reciprocal of a hyperbolic cosine on an interval of logarithmic length.
- **Equation 30**: the number of singular values above the relative threshold $\varepsilon$ is about $\frac2{\pi^2}\log\Lambda$ times the inverse hyperbolic cosine of $\varepsilon^{-2}$, where $\Lambda$ is the length. For small $\varepsilon$ this is about $\frac4{\pi^2}\log\Lambda\,\log\frac1\varepsilon$. The kernel splits into two halves with the same count.

## Limits

- The derivation is asymptotic and not rigorous. The paper says that a rigorous one follows from work of Widom from 1966 on such convolutions.
- Singular values measure the error in the mean square and for linear approximations.

> [!notation]
> - $\varepsilon$ — the threshold relative to the largest singular value.
> - $\Lambda$ — the length of the interval of energies times the inverse temperature.
