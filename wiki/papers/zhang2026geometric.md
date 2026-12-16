---
type: paper
title: "A Geometric View for Understanding Concept Learning and Neuron Interpretation in Sparse Autoencoders"
authors: [Chenhao Zhang, Chris Lin, Xiaojian Chen, Hanqi Feng, Su-In Lee]
year: 2026
venue: "arXiv preprint"
arxiv: "2606.07007"
summary: Formalizes concept learning in sparse autoencoders as set alignment and gives geometric conditions, error bounds and capacity limits for representing concepts by neurons, including accounts of splitting and absorption.
review: draft
---

## What it shows

- Formalizes concepts as subsets of the data and distinguishes detection, separation and approximation of a concept by a ReLU neuron or a multi-neuron unit (Section 3.3, Definitions 3.1–3.3).
- Proves that a concept can be separated from its complement by one neuron if and only if its convex hull is disjoint from the closure of the convex hull of the complement, and gives the corresponding condition for separation by finitely many neurons (Theorems 4.2 and 4.4, Section 4.1).
- Gives a condition and an error rate for approximating a concept by a finite unit (Theorem 4.6 and Proposition 4.7, Section 4.2), and a capacity bound on the number of concepts that can be assigned distinct neuron sets of bounded size (Theorem 4.8, Section 4.3).
- Connects the framework to feature splitting, absorption, feature families and hierarchical concepts (Appendix A.4), and describes a Galois connection between human concepts and learned neuron regions (Theorem 4.9).

## Limits

The theoretical results are existence results: they allow the encoder parameters and the number of neurons to be chosen freely and characterize what is representable, not whether training recovers the required neurons. The paper's account of feature splitting is descriptive and does not give a quantitative prediction for a given activation distribution and dictionary widths.
