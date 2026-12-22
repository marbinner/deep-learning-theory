---
type: paper
title: "The Complexity Dynamics of Grokking"
authors: ["Branton DeMoss", "Silvia Sapora", "Jakob N. Foerster", "Nick Hawes", "Ingmar Posner"]
year: 2024
venue: "Physica D: Nonlinear Phenomena"
arxiv: "2412.09810"
doi: "10.1016/j.physd.2025.134859"
summary: "Measures the complexity of a network by how small its weights can be compressed without changing the loss much, and finds that it peaks at memorisation and falls as the network generalises."
review: draft
---

## What it shows

- It bounds the complexity of a network from above by the compressed size of a simplified copy of its weights, chosen so that the training loss changes by less than a fixed amount (Section 3.1, Algorithm 1).
- In transformers with one or two layers trained on addition, subtraction, multiplication and division modulo 113, all regularised models grok. Their complexity is largest at memorisation and falls during generalization (Section 5, Figures 2 and 10).
- Models without regularisation do not grok in these experiments and tend to stay at high complexity (Section 5, Figures 3 and 10).
- It proposes a regulariser that adds noise to the weights and penalises the entropy of their singular values, on top of weight decay. The resulting networks compress further than those trained with weight decay alone (Sections 4.1, 4.2 and 5).
- It suggests that "a complexity phase transition is the central mechanism driving the grokking phenomenon", and calls a small weight norm one of several ways for a network to be simple and insufficient as an explanation (Section 6).

## Limits

- That the fall of complexity causes the generalization is a suggestion. The experiments show that the two happen together.
- The measured complexity is an upper bound, and the rise and fall is visible only if the bound is tight. With a simpler compression it is not seen for addition and subtraction under weight decay (Appendix, Figure 7).
- The bound on the test error that follows from the complexity is vacuous for every model (Figure 6).
- The tasks are four operations with one modulus.
