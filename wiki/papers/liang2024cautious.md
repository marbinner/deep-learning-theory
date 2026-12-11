---
type: paper
title: "Cautious Optimizers: Improving Training with One Line of Code"
authors: [Kaizhao Liang, Lizhang Chen, Bo Liu, Qiang Liu]
year: 2024
venue: "arXiv preprint"
arxiv: "2411.16085"
summary: "Masks the update of any momentum-based optimizer where its sign disagrees with the current gradient, rescales the step by the surviving coordinates, and preserves the base optimizer's Hamiltonian and its convergence."
review: draft
---

## What it shows

- Introduces cautious optimizers (C-AdamW, C-Lion and others): a momentum-based optimizer whose update is zeroed coordinate-wise where its sign disagrees with the current gradient, with the step size rescaled to compensate (Algorithm 1, Section 1).

> [!notation]
> - $\Psi$ — a monotonic mapping of the Hamiltonian+Descent system of the source's equation (2).
> - $\mathcal{K}$ — the kinetic-energy part of the source's Hamiltonian, $\mathcal{H} = \mathcal{L} + \mathcal{K}$.
- Theorem 2.1: for continuous-time momentum methods with a Hamiltonian+Descent structure, the mask of the update makes the Hamiltonian and the loss decrease at least as fast as in the original system, and the loss decreases monotonically, when the mask satisfies the sign conditions of that theorem.
- Corollary 2.2: if the norm of the source's mapping $\Psi$ is positive definite, $\Psi(0)=0$ and the Hamiltonian $\mathcal{H}=\mathcal{L}+\mathcal{K}$ is differentiable, then bounded solutions of the cautious dynamics converge to a stationary point of the Hamiltonian, as in the original system.
- Theorems 2.3 and 2.4: in discrete time, from the same starting point, one cautious step decreases the loss at least as much as one base step for step sizes within a bound (2.3), and, under a stronger mask condition, one cautious step decreases the cautious optimizer's own loss at every step (2.4).
- Experiments: cautious variants beat their bases — C-AdamW over AdamW and C-Lion over Lion in perplexity on C4 (Table 1) and C-AdamW over AdamW on FineWeb-Edu (Table 2), C-AdamW, C-LaProp and C-MARS over their bases in top-1 accuracy on Mini-ImageNet (Table 4), and cautious gradient descent with momentum over gradient descent with Polyak momentum on a 2D toy (Section 3.1); on C4 the hyperparameters of the base optimizer are kept, on FineWeb-Edu each optimizer's hyperparameters are searched (Sections 3.1 to 3.3, Appendix C).

## Limits

- The comparison of one cautious step with one base step (Theorem 2.3) holds only from the same starting point and within a bound on the step size; the paper itself notes that extending the advantage to several steps is hard because the two optimizers then explore different regions (Section 2.3).
- The empirical gains in perplexity between tuned AdamW and tuned C-AdamW are small (0.1 to 1.0 per cent, Table 2), and the mask ratio is not constant over training (it stabilizes around 0.55 on LLaMA 100M, Appendix B).
- The theory is for the continuous-time forms of Hamiltonian+Descent methods and for the discrete-time one-step comparisons; it does not prove a faster convergence rate for the cautious optimizers in practice (Section 5, future work).
