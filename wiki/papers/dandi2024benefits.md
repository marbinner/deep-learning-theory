---
type: paper
title: "The Benefits of Reusing Batches for Gradient Descent in Two-Layer Networks: Breaking the Curse of Information and Leap Exponents"
authors: [Yatin Dandi, Emanuele Troiani, Luca Arnaboldi, Luca Pesce, Lenka Zdeborová, Florent Krzakala]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235:9991-10016"
arxiv: "2402.03220"
summary: Proves that two gradient steps that reuse a batch of order d learn every target direction outside the subspace of polynomially hard directions, while symmetric directions remain hard in finite time.
review: draft
---

## What it shows

- Studies multi-pass full-batch gradient descent on a two-layer network with Gaussian inputs, a multi-index target with orthogonal directions, the squared loss and batches of size proportional to $d$, with the second layer fixed at a symmetric initialization (Section 2).
- Defines the subspace $P^\star$ of directions that are invisible to every polynomial transformation of the target, and the smaller subspace $A^\star$ of directions invisible to every analytic transformation, which is contained in $P^\star$ because every polynomial is analytic (Definition 3.1).
- Proves that after two gradient steps on the same batch, every direction in the orthogonal complement of $P^\star$ has an overlap of order one with the first-layer weights, and that with enough neurons the weights span that complement (Theorem 3.2, positive part).
- Proves the matching obstruction: if every target direction lies in $A^\star$, then no direction is learned in any finite number of gradient steps, however often the batch is reused (Theorem 3.2, negative part).
- Identifies two sufficient symmetries for hardness: even symmetry in a direction (Definition 3.3) and even symmetry up to an orthogonal transformation of the perpendicular subspace (Definition 3.4), and proves that the latter subspace lies in $A^\star$ (Proposition 3.5). The source gives a committee machine and even single-index targets as examples.
- Compares this with one-pass gradient descent, whose finite-time learning is limited by the information exponent and leap index, and says that the result disproves the conjecture of [[abbe2023leap]] that reusing a batch can reduce the sample complexity only to the correlational statistical query bound (Section 1).
- Reports simulations of the overlaps for single-index and multi-index targets, comparing one-pass and multi-pass gradient descent and symmetric and non-symmetric targets (Section 3.3 and Figures 1 and 2).

## Limits

- The positive result is weak recovery of target directions, not a bound on test error: the source says that once recovery is reached, training the second layer on an independent batch gives generalization (Section 3.4), but its main theorem is about the first layer.
- The theorem holds in the proportional limit where the number of samples divided by the input dimension is a positive constant, with a finite number of gradient steps, Gaussian inputs and a target with fixed finite number of directions.
- The network's second layer is held fixed and symmetrically initialized, and the activation and link must meet derivative and non-degeneracy conditions. The source says the proof's class of hard directions may not be the largest possible set.

> [!notation]
> - $P^\star$ — the subspace of target directions whose expectation against every polynomial image of the target vanishes.
> - $A^\star$ — the subspace of target directions whose expectation against every analytic image of the target vanishes.

## Remarks

- The source writes the number of hidden neurons as `p`; this note calls it the width in words and reserves $m$ for it, because $p$ is the number of parameters in the wiki.
- The source writes the number of target directions as `k` and the input dimension as $d$; the batch ratio is written `\alpha`.
