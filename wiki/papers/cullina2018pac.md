---
type: paper
title: "PAC-learning in the presence of evasion adversaries"
authors: [Daniel Cullina, Arjun Nitin Bhagoji, Prateek Mittal]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1806.01471"
summary: "Defines the adversarial VC dimension under evasion attacks and computes it for halfspaces as d + 1 - dim(V_B), which is d + 1 for a bounded l_p ball."
review: draft
---

## What it shows

- Extends PAC learning to evasion adversaries through corrupted hypothesis classes, and defines the adversarial VC dimension as the VC dimension of the corrupted class (Sections 2 and 3).
- States that the family of halfspace classifiers on $\mathbb{R}^d$ has VC dimension $d+1$, and computes the adversarial VC dimension of that family under an $\ell_p$ norm constraint as $d+1$ minus the dimension of the largest subspace in the constraint set, which is $d+1$ for a bounded ball (Section 4, the paragraph before Theorem 2 and Theorem 2).
- Shows that the adversarial VC dimension can be larger than the standard VC dimension for other hypothesis classes (Section 5), and smaller for halfspaces under a constraint set whose largest subspace is nonzero (Section 4).

## Limits

- The paper's subject is learning under evasion attacks; the VC dimension of halfspaces is used there as a known fact, and the paper refers to a textbook for its proof rather than proving it.
- The result is stated for halfspaces with a sign that is undefined on the boundary, which the paper notes is a simplification.
- The published version (NeurIPS 2018) is titled "PAC-learning in the presence of adversaries"; the arXiv version is titled "PAC-learning in the presence of evasion adversaries".
