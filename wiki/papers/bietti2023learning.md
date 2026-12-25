---
type: paper
title: "On Learning Gaussian Multi-index Models with Gradient Flow"
authors: [Alberto Bietti, Joan Bruna, Loucas Pillaud-Vivien]
year: 2023
venue: "arXiv preprint (journal article by the same authors: \"On learning Gaussian multi-index models with gradient flow part I: General properties and two-timescale learning\", Communications on Pure and Applied Mathematics 78(12), 2354-2435, 2025, DOI 10.1002/cpa.70006)"
arxiv: "2310.19793"
summary: "Gradient flow on the hidden subspace of a Gaussian multi-index model, with the link function optimal at every moment, finds the subspace and escapes each saddle on its way within a time that is a power of the dimension."
review: draft
---

## What it shows

The inputs are standard Gaussian and the target depends on a fixed number of hidden directions. The model has an orthonormal frame as its first layer. Its link function is the best one for the current subspace at every moment (Section 3.1), and the subspace follows gradient flow on the population loss from a uniformly random start.

- **Theorem 3.7** (informally Theorem 1.3): the hidden subspace is the only local minimum of the loss. Every other critical point is a saddle or a global maximum.
- **Theorem 3.25** (informally Theorem 1.4): with high probability over the start the flow passes near a sequence of saddles and converges to the hidden subspace. It escapes each saddle within a time of order at most $d^{\kappa-1}$, or $\log d$ when that is larger. Here $\kappa$ is the exponent of the step, which is counted relative to the directions already found. For one hidden direction it is the information exponent of the target.
- **Lemma D.3** bounds the growth of the correlation from above. With it Lemma 3.28 shows that the directions of the later steps still have a correlation of order $d^{-1/2}$ at the time scale of the current step. So a step does not begin early.
- **Theorem 4.1**: when the link is known and radial, a time of order at most $d^{\kappa/2-1}$ is enough, or $\log d$ when that is larger. For one hidden direction and a known link, Section 1.1 quotes the same exponent from [[benarous2021online|Ben Arous et al. (2021)]].
- **Theorem 4.3** (informally Theorem 1.5): with several hidden directions there are known links for which the flow ends in a bad local optimum with high probability.

## Limits

- The results are for the population loss and for a link that is fitted infinitely fast. The sample size of order $d^{\kappa}$ in Section 5 rests on an informal argument.
- Theorems 3.25 and 4.1 bound the times from above only. The lower side of the first is in Lemmas D.3 and 3.28.
- The proof of Theorem 3.25 in Appendix D.1 prints times with the exponent $\kappa-1/2$. The inequality that it integrates gives $\kappa-1$, as the theorem states.

> [!notation]
> - $\kappa$ — the information exponent of the target, or of a step relative to the directions already found.
