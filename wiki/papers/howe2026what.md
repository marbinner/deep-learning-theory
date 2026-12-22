---
type: paper
title: "What Makes a Representational Prior Work? Feature Families, Label-Free Invariances, and Critical Windows in Grokking"
authors: [Gunner Levi Howe]
year: 2026
venue: arXiv preprint
arxiv: "2607.12735"
summary: Tests which auxiliary objectives on the representation bring grokking forward in small networks on modular arithmetic, and measures how the delay grows with a weight norm that is held fixed, with and without such an objective.
review: draft
---

## What it shows

- In a small transformer on modular arithmetic the number of epochs to generalization grows steeply with the value at which the total weight norm is held: the fit is an exponential with a slope of $0.344$ per unit of norm, 31 times for every ten units. The author calls it a lower bound, because no run at the largest norms generalizes within the budget (Section 6, Figure 2; three seeds for each value).
- With an auxiliary objective that pulls together the representations of equivalent inputs, the slope falls to $0.020$ (Section 6).
