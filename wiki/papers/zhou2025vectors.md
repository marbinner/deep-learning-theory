---
type: paper
title: "On Task Vectors and Gradients"
authors: [Luca Zhou, Daniele Solombrino, Donato Crisostomi, Maria Sofia Bucarelli, Giuseppe Alessio D'Inverno, Fabrizio Silvestri, Emanuele Rodolà]
year: 2025
arxiv: "2508.16082"
review: draft
summary: Proves that under full-batch gradient descent a one-epoch task vector is the scaled negative task-loss gradient, and that task arithmetic on multi-epoch vectors matches multitask training up to a second-order curvature term.
---

## What it shows

> [!notation]
> - $\alpha$ — the scaling coefficient that task arithmetic applies to the multitask vector (Equation (1) of the paper).

- Proves that under full-batch gradient descent with learning rate $\eta$ on each task's empirical loss, the multitask vector after one epoch is exactly $-\eta$ times the gradient of the sum of the task losses at the pre-trained weights, and that after $k > 1$ epochs it equals minus $\eta$ times the sum of the per-task gradients at the multitask iterates, plus a curvature term of order $\eta^2$ plus $O(\eta^3)$ (Proposition 1, equation (12)). Consequently the parameters of task arithmetic with scaling $\alpha$ equal those of gradient descent on the summed loss with learning rate $\alpha\eta$ after one epoch, and differ by the same second-order term after $k > 1$ epochs (Theorem 1).
- Derives explicit uniform bounds on the second-order term for depth-$L$ feed-forward networks with bounded weights and inputs and activations with bounded first and second derivatives (Theorem 2); for ReLU the Hessian term vanishes.
- Reports empirically, across seven vision benchmarks, that the first epoch contributes the largest share of the total gradient norm, that the gradients of the first five epochs keep a cosine similarity above 0.8 with the first epoch's, and that merging models fine-tuned for one epoch performs comparably to merging models fine-tuned to convergence (Section 2.1, Figures 2 and 3).

## Limits

The theory is for full-batch gradient descent; the paper says the analysis does not exactly apply to stochastic or adaptive optimizers and leaves SGD to future work, and the closed-form bound is for feed-forward networks only, not for CNNs or transformers (Section 5). The empirical claims are about the vision benchmarks tried. The claim that task proficiency and mergeability differ rests on Figures 2 and 4.
