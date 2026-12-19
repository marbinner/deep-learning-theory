---
type: paper
title: "Insights on representational similarity in neural networks with canonical correlation"
authors: ["Ari S. Morcos", "Maithra Raghu", "Samy Bengio"]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1806.05759"
summary: Develops projection-weighted canonical correlation analysis as a similarity index between neural network representations, and finds that wider networks converge to more similar solutions than narrow ones.
review: draft
---

## What it shows

- Improves canonical correlation analysis into projection-weighted CCA, which weights the canonical directions by how much of the original outputs each accounts for, so that the index tells signal from noise; it builds on SVCCA (Raghu et al., 2017) (abstract, Section 2.2).
- Across groups of convolutional networks trained on CIFAR-10 from different random initializations, networks that generalize converge to more similar representations than networks that memorize, larger networks converge to more similar solutions than smaller networks (groups of five, measured with projection-weighted CCA), and networks with identical topology but different learning rates converge to distinct clusters of solutions (abstract, Sections 3.1–3.3).
- For recurrent networks, the hidden state is highly variable over the course of a sequence even after accounting for linear transforms, and RNNs converge in a bottom-up pattern over training (abstract, Section 4.1).

## Limits

- The comparison is through similarity indexes: the paper's own account is that the CCA distance goes to zero as the number of units grows, because each unit is a draw from a Gaussian process in the infinite-width limit (Section 3.2); the paper offers no proof beyond this observation.
- The findings are measurements on trained CNNs and RNNs; the paper proves nothing about why wider networks are more similar, and the lottery-ticket reading it offers for the width effect is a hypothesis, not a result (Section 3.2).