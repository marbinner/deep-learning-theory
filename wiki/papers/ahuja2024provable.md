---
type: paper
title: "On Provable Length and Compositional Generalization"
authors: [Kartik Ahuja, Amin Mansouri]
year: 2024
venue: "arXiv preprint"
arxiv: "2402.04875"
doi:
summary: "Proves that limited-capacity deep sets, transformers, state-space models and recurrent networks achieve length and compositional generalization under sufficient token diversity and regular closed support."
review: draft
---

## What it shows

- Defines compositional generalization for sequence models: the training distribution is over sequences of length up to T, while the test distribution at length T has support equal to the Cartesian product of the marginal token supports (Definitions 1–2).
- Theorem 4 for deep sets: with the structured single-hidden-layer deep-set assumption, realizability, every token marginal having full support on the unit cube in token space, and a non-empty regular closed joint support, the $\ell_2$ risk minimizer generalizes to every sequence in the product cube at every length and therefore achieves length and compositional generalization (Section 4).
- The proof shows linear identification of the learned token representation with the true representation. The paper extends the guarantees to deep sets with a continuously differentiable diffeomorphism output (Theorem 5) and to transformers (Theorems 6–7), and discusses extensions to state-space models and recurrent networks under their structural assumptions; high-capacity versions can fail without chain-of-thought supervision (Section 4).

## Limits

The main-body results assume infinite training data, realizability of the target in the hypothesis class, continuous token distributions with full marginal support on the unit cube, and a regular closed joint support; the paper states that this support condition does not hold for discrete tokens and provides some extensions in Appendix Theorem 17. The architectures must satisfy the limited-capacity structural assumptions. The experiments verify the theory but are not a proof for unconstrained architectures.
