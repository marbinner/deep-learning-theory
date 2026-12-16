---
type: paper
title: "Optimal Representation Size: High-Dimensional Analysis of Pretraining and Linear Probing"
authors: ["Valentina Njaradi", "Clémentine Dominé", "Rachel Swanson", "Marco Mondelli", "Andrew M. Saxe"]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2605.20105"
summary: "An analytically solvable two-stage model of pretraining and linear probing shows that with abundant pretraining but scarce downstream data, maximally compressed representations are optimal for generalisation."
review: draft
---

What the source does: formalises structure extraction as principal component analysis on unlabelled pretraining samples and downstream learning as linear regression on a separate labelled dataset, both from rank-one spiked covariance models in the proportional high-dimensional regime, and derives exact asymptotic expressions for estimation, generalisation and training errors as functions of the fraction of the representation that is kept. Its results show that pretrained representations strongly influence downstream generalisation and characterise the optimal representation size across data regimes.

What the source reports:

- With abundant pretraining but scarce downstream data, maximally compressed representations are optimal; with limited pretraining data, higher-dimensional representations generalise better (Corollaries 1 and 2 give the phase boundaries in the plane of the two sample sizes).
- A broad interior region of the phase diagram exists in which additional pretraining data yields larger reductions in generalisation error than labelled samples, quantifying a trade-off between pretraining and supervision.
- Increasing the signal-to-noise ratio shrinks the region where compression is beneficial; increasing the spike strength or the task-spike alignment expands it.
- The phenomenology is observed beyond the idealised model, in autoencoders and in linear probing of pretrained transformers.