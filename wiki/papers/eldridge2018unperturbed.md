---
type: paper
title: "Unperturbed: spectral analysis beyond Davis-Kahan"
authors: [Justin Eldridge, Mikhail Belkin, Yusu Wang]
year: 2018
venue: "Proceedings of Algorithmic Learning Theory, PMLR 83, 321–358"
arxiv: "1706.06516"
summary: Gives eigenvalue and eigenvector perturbation bounds that use the interaction of the perturbation with the unperturbed matrix, applies them to the stochastic blockmodel, and recalls Weyl's and Davis–Kahan's bounds.
review: draft
---

## What it shows

- Section 1 recalls Weyl's theorem (Theorem 1) and the Davis–Kahan theorem (Theorem 2) for symmetric matrices, as the classical bounds whose dependence on the worst-case perturbation this paper improves upon.
- Section 2 applies the new bounds to the stochastic blockmodel, with consistency of a clustering algorithm (Theorem 4).
- Sections 3 and 4 develop eigenvalue and eigenvector perturbation bounds that depend on randomness or on the structure of the perturbation rather than on its operator norm alone.

## Limits

- The improved bounds need assumptions on the perturbation or its relation to the unperturbed matrix; the classical Weyl and Davis–Kahan bounds hold in the general deterministic setting.
