---
type: paper
title: "A mathematical perspective on Transformers"
authors: [Borjan Geshkovski, Cyril Letrouit, Yury Polyanskiy, Philippe Rigollet]
year: 2025
venue: "Bulletin of the American Mathematical Society 62, 427-479"
arxiv: "2312.10794"
doi: 10.1090/bull/1863
summary: "Surveys a model of a transformer as a mean-field interacting particle system on the sphere, in which self-attention couples the tokens, and proves that they cluster into one point in several regimes."
review: draft
---

## What it shows

- A transformer whose tokens are normalized to the unit sphere and whose only operation is self-attention is a flow of tokens on the sphere, the empirical measure of the tokens solving a continuity equation, and the flow ascends an interaction energy whose global maxima are point masses.
- The tokens converge to a single point for almost every initial configuration at zero inverse temperature (Theorem 4.1), for inverse temperature at most a constant over the number of tokens (Theorem 4.3), for inverse temperature at least a constant depending on the dimension times the square of the number of tokens (Theorem 5.1), and, after earlier work, at every inverse temperature when the dimension is at least three (Theorem 6.1).
- When the dimension is at least the number of tokens and the initial tokens are drawn uniformly at random, the convergence to the single point is exponentially fast (Theorem 6.3, from the cone-collapse lemma 6.4); when the dimension is much larger than the number of tokens the whole evolution is described by one scalar curve (Theorem 6.9).
- The paper also sets out open problems: metastability at large inverse temperature (Problem 1), random parameter matrices (Problem 2), the dynamics on the circle and its link with the Kuramoto model (Section 7), the strict saddles of the energy on the circle (Problem 3), and the BBGKY hierarchy (Problem 4).

## Limits

- The analysis is for the toy model with layer normalization reduced to projection onto the unit sphere and with the feed-forward layer omitted; the paper says the analysis of the complete transformer is beyond its methods (Section 2.3.2).
- The clustering theorems are for the three parameter matrices equal to the identity, with the extension to an identity value matrix and arbitrary query and key matrices stated in several of them, and the limits are as the depth goes to infinity; the paper notes that numerical experiments show a long metastable phase with several clusters that the theory does not explain (Section 6.3).
- Theorem 6.1 is recalled from earlier work rather than proved in this paper.
