---
type: paper
title: "High-Dimensional Learning Dynamics of Attention-Indexed Models"
authors: [Yizhou Xu, Margarita Sagitova, Lenka Zdeborová, Florent Krzakala]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.03858"
summary: "Proves high-dimensional limits of online SGD on models that see Gaussian tokens through attention matrices of extensive rank: an infinite moment hierarchy for tied weights, two timescales for untied ones."
review: draft
---

## What it shows

- Studies attention-indexed models: the loss depends on a sequence of Gaussian tokens only through the bilinear scores of a fixed number of query-key matrices, each of extensive rank. Two-layer networks with quadratic activation and one softmax attention layer in a teacher-student setting are special cases (Section 2).
- Proves that the population loss converges to a function of finitely many traces of the matrices (Theorem 1).
- For tied matrices $S_k=W_kW_k^\top$, proves that the normalized moments of online SGD converge, on every fixed interval of rescaled time, to the solution of an infinite system of ordinary differential equations (Theorem 2), and that truncating the system at a finite degree makes an error exponentially small in the degree when the weight decay is large (Corollary 2).
- Shows on a quadratic example that no fixed finite-dimensional equation with a continuous map from the initial spectrum can reproduce all trajectories, so the hierarchy is not an artefact of the proof (Appendix D.3).
- For untied attention matrices, each the product of two different trained factors, proves a fast evolution of the trace means and a slow evolution of the other moments (Theorem 3), and a dichotomy: the student finds its teacher on the slow scale if the fast phase breaks the symmetry between them, and otherwise stays uninformed on that scale (Corollary 4).
- For SGD directly on $S_k$, proves closure on finitely many parameters and a bottleneck of the information-exponent type (Theorem 4, Corollary 7).

## Limits

- The inputs are Gaussian, the number of tokens and of matrices is fixed while the token dimension grows, and every step uses a fresh sample. The authors leave repeated samples and the longer timescales of higher information exponents open (Section 5).
- The tied and untied theorems need a weight decay that is large enough; its role is to control the spectrum and to prevent a blow-up in finite time. The untied theorem also assumes a positive imbalance between the factors and strong convexity along the trajectory (Assumptions 2, 4 and 5).
- The dynamics covers the matrices $S_k$ only. The authors say that they do not derive the full dynamics of all query, key and value matrices of a deep transformer (Section 5).
- The time horizon is a fixed interval of rescaled time. Convergence for all time is not claimed for the finite-dimensional process.
