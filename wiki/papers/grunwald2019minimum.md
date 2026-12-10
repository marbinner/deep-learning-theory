---
type: paper
title: "Minimum Description Length Revisited"
authors:
  - Peter Grünwald
  - Teemu Roos
year: 2019
venue: International Journal of Mathematics for Industry
arxiv: "1908.08484"
doi: 10.1142/S2661335219300018
summary: An introduction to and survey of the minimum description length principle, covering universal distributions, stochastic complexity, consistency and the connection to deep learning.
review: draft
---

## What it shows

- The minimum description length principle selects a model by the code length of the data under a universal distribution, and the NML distribution is the universal distribution with the smallest worst-case regret (Sections 2.1 and 2.4).
- For a regular $k$-dimensional parametric model the code length of each universal code the survey reviews is bounded by the negative log-likelihood plus $\frac{k}{2}\log n$ and a constant, the MDL or BIC expansion (Section 2.2).
- The no-hypercompression inequality bounds, under a simple null hypothesis, the probability that any alternative universal distribution compresses the data by $K$ or more code length units (Section 3.3).
- MDL model selection is consistent in wide generality, and MDL estimation converges at fast rates, under conditions the survey states (Section 6).
- The survey reviews the connection of MDL to flat minima and to PAC-Bayesian bounds, which relate the generalization error to the number of bits needed to describe the parameters and the data (Section 6.4).

## Limits

- The survey is an introduction and review, not a new proof: it states its results with a reference to the paper that proves them, and the reader who needs a proof is sent there.
- It does not prove that a flat minimum generalizes better; it reports that the PAC-Bayesian bounds make the link between description length and generalization precise, and says that this use of the principle is less direct than the model selection it develops.
- It covers statistical models; the statements about networks are about the bounds that apply to them, not about a trained network of a particular architecture.
