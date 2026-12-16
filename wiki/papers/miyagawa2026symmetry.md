---
type: paper
title: "Symmetry-quotient Flatness and Generalization"
authors: [Taiki Miyagawa]
year: 2026
venue: "ICONIP 2026 (extended abstract); this version is the full paper"
arxiv: "2609.31634"
summary: Defines quotient flatness as the Hessian trace on the quotient manifold by function-preserving symmetries and proves a path from quotient stability to flatness, smoothness and generalization.
review: draft
---

## What it shows

- For a smooth function-preserving group action on the parameter manifold, defines the regular quotient manifold, the quotient model, the empirical square loss and quotient flatness as the trace of the Riemannian Hessian of that loss at an interpolation solution (Section 3, Definition 1).
- Proves that at an interpolation solution of the square loss, quotient flatness equals the average squared quotient-gradient norm of the sample outputs (Proposition 1).
- Under a local gauge-fixing section with first-layer factorization, a bound of the first-layer gradient by the quotient gradient, and nonzero training inputs (the source's condition `\rho \neq 0`), proves that quotient flatness controls the average squared input gradient at the training examples (Theorem 4.1).
- Defines quotient linearized SGD on the tangent space and one-step mean-square quotient linear stability; proves that stability implies the explicit bound that quotient flatness is at most twice the batch size divided by the learning rate (Definition 2 and Theorem 4.2), and extends this to higher-order tensor moments (Theorem 4.3 and Corollary 1).
- Under a local gauge-fixing section with first-layer factorization and gradient control, nonzero training inputs (the source's condition `\rho \neq 0`), a balanced local covering condition, a Lipschitz and bounded target, and local affinity of the quotient model, proves a population generalization bound linear in quotient flatness (Theorem 5.1) and hence in the stability bound (Corollary 2). The paper reports empirical illustrations on two-layer ReLU teacher-student regression and MNIST (Figures 1 to 3).
- The paper's stated pipeline is quotient linear stability, then quotient flatness, then input smoothness, then generalization (Section 1).

## Limits

- The theory is for square loss and interpolation solutions; the paper states that cross-entropy introduces a curvature-residual term that breaks the exact interpolation identity, and that the global permutation quotient is stratified, so extending beyond the regular stratum may need orbifold or stratified geometry (Section 6).
- The generalization bound needs a local gauge-fixing section with first-layer factorization and gradient control, nonzero training inputs, a balanced local covering condition, boundedness, a Lipschitz target and local affinity of the quotient model; the paper says the covering condition is restrictive when high-dimensional data are diffuse (Section 5).
- The empirical evidence is limited to small teacher-student two-layer ReLU regression and an MNIST visualization; the paper says reproducing flatness-generalization phenomena in deep architectures is difficult and tied to the known flatness criticism (Section 6).
- The paper does not compare its quotient flatness across optimizers or across architectures, nor does it prove that quotient flatness predicts test error without the covering and locality assumptions.
