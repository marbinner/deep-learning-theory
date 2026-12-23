---
type: paper
title: "Symmetry-Compatible Principle for Optimizer Design: Embeddings, LM Heads, SwiGLU MLPs, and MoE Routers"
authors: [Tim Tsz-Kit Lau, Weijie J. Su]
year: 2026
venue: "arXiv preprint"
arxiv: "2605.18106"
summary: "Asks that the rule of training commutes with the symmetries of each matrix of weights, and shows that for rotations on both sides this leaves exactly the rules that act on the singular values, such as Muon."
review: draft
---

## What it shows

- **Bi-orthogonal equivariance** (Definition 3.1). A map $\mathcal{U}$ of matrices has this property if $\mathcal{U}(PGQ^\top)=P\,\mathcal{U}(G)\,Q^\top$ for all orthogonal matrices $P$ and $Q$. The step of a rule then does not depend on the choice of coordinates before and behind the matrix.
- **Which maps have it** (Theorem 3.7). A continuous map has the property exactly if it keeps the singular vectors and acts on the singular values. So Muon and other rules that use the polar factor have it. Nesterov momentum keeps it (Proposition 3.1).
- For matrices with fewer symmetries, such as embeddings, the paper derives other rules from the same principle.

## Limits

- The definition is for square $P$ and $Q$, so it does not compare networks of different widths.
- What is said here was read in version 5 on arXiv, of October 2026: the abstract, Section 3.2 and the statement of Theorem 3.7. The experiments were not read for this note.

> [!notation]
> - $\mathcal{U}$ — the map from the gradient or the momentum to the step.
> - $G$ — a matrix, for example the gradient.
> - $P$, $Q$ — orthogonal matrices.
