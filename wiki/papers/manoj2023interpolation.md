---
type: paper
title: "Interpolation Learning With Minimum Description Length"
authors:
  - Naren Sarayu Manoj
  - Nathan Srebro
year: 2023
venue: arXiv preprint
arxiv: "2302.07263"
summary: Proves that the minimum description length rule that interpolates the training set overfits in a tempered way, with asymptotic error twice the Bayes error under random label noise.
review: draft
---

## What it shows

- An interpolating minimum description length rule, which returns the shortest program that fits the training set exactly, has an expected description length of at most the length of any reference program plus $m$ times the binary entropy of its error, plus a term of the order of the logarithm of the sample size and of the disambiguation prefix length (Corollary 3.2).
- Its expected error on a finite sample is at most an agnostic function of the error of any competitor program, plus a term of order the description length of that program plus the logarithm of the product of the sample size and the disambiguation prefix length, divided by the sample size, for every source distribution (Theorem 2.1).
- Under random label noise its expected error converges to $2 L^\star (1 - L^\star)$, twice the Bayes error, so interpolating minimum description length is not consistent (Corollary 2.3).

## Limits

- The results are about the rule that returns the shortest program that interpolates, in the Turing or Kolmogorov sense of description length; the paper notes that its analysis does not apply to a rule that minimizes runtime or the number of network edges, because the short program it constructs has double-exponential runtime.
- The paper does not know whether the agnostic bound is tight, and leaves open whether some distribution makes the error exceed the sampling curve.
- It is a preprint and has not been published in a journal or a conference proceedings.
