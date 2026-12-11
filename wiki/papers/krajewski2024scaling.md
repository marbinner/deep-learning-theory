---
type: paper
title: "Scaling Laws for Fine-Grained Mixture of Experts"
authors: [Jakub Krajewski, Jan Ludziejewski, Kamil Adamczewski, Maciej Pióro, Michał Krutul, Szymon Antoniak, Kamil Ciebiera, Krystian Król, Tomasz Odrzygóźdź, Piotr Sankowski, Marek Cygan, Sebastian Jaszczur]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning, PMLR 235:33270-33288"
arxiv: "2402.07871"
summary: "Introduces the granularity of a mixture-of-experts layer and fits a scaling law in parameters, tokens and granularity, whose compute-optimal allocation keeps the sparse model ahead of the dense one as the budget grows."
review: draft
---

## What it shows

- A scaling law for a fine-grained mixture of experts that adds the granularity `G`, the ratio of the feed-forward hidden dimension to the expert hidden dimension, to the two-term form of its Eq. (1): the loss is a constant term, a term in the total non-embedding parameter count `N`, and a term in the number of training tokens `D`, where only the constant of the parameter term depends on granularity, through a power law with an offset.
- The law is fitted to more than 100 decoder-only Transformer runs with 129 million to 3.7 billion non-embedding parameters, on 16 to 130 billion tokens, with granularity between 1 and 16 and the expansion rate fixed at 64; the root-mean-square error is 0.015 and the exponents are 0.115 in parameters and 0.147 in tokens for the mixture of experts, against 0.126 and 0.127 for dense models.
- The exponent in the number of tokens is larger for the mixture of experts than for the dense model, and the exponent in the parameters smaller, which the paper reads as a slower start and a better rate for the sparse model.
- The compute-optimal configuration for a budget, solving for the number of parameters, the number of tokens and the granularity under the source's model of the FLOP cost of routing, has a granularity that grows with the budget, from 8 at a budget of about 3e18 FLOPs to 64 at about 5e25; the common choice of an expert the size of the feed-forward layer is almost never optimal.
- Under this allocation the mixture of experts is more efficient than the dense Transformer at every budget, and the factor by which the dense model's budget must grow to match it rises from about 20 at 1e20 FLOPs to more than 40 beyond 1e25.

## Limits

- The paper attributes the opposite conclusion of [[clark2022unified]] to a fixed training duration, and says that the advantage reverses only for such short schedules, where both models are undertrained; it tests one expansion rate (64) in the main text and one other (16) in an appendix.
- The scaling law is a fit, not a derivation, and the compute-optimal allocation depends on a model of the FLOP cost of routing with two constants assumed rather than measured (Appendix E).
- At very high granularity the loss stops falling: the paper reports a decline at a granularity of 64 in models whose router has more parameters than the active experts, and says that expert initialization or the routing algorithm might change this (Section 7).
- All models are trained on C4, whose size the paper treats as infinite for its runs, with one optimizer, one schedule and one routing algorithm, so the coefficients are those of this recipe.
- The note records the author list of the arXiv version, 2402.07871, which puts Jakub Krajewski first. The published version, PMLR 235:33270-33288, puts Jan Ludziejewski first and Jakub Krajewski second, with the rest of the order unchanged.
