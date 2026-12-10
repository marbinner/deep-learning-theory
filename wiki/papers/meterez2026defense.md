---
type: paper
title: "A Defense of the Quadratic Model"
authors: [Alexandru Meterez, Pranav Ajit Nair, Depen Morwani, Cengiz Pehlevan, Sham Kakade, Alex Damian]
year: 2026
venue: "arXiv preprint"
arxiv: "2607.21716"
summary: Tests how far the quadratic Taylor expansion of the loss predicts LLM pretraining, measures the Hessian spectrum, and finds that training runs near a deterministic or stochastic edge of stability.
review: draft
---

## What it shows

- A 150M-parameter transformer trained on 3B tokens from FineWeb, continued from checkpoints every 10% of training on the local quadratic expansion of the loss, follows the true validation loss for windows that last up to 10% of the total budget; the agreement is better late in training than at the start.
- The local quadratic expansion is taken with the Gauss-Newton matrix rather than the full Hessian, so that the surrogate objective is convex; the paper calls this the `quad` loss, and the linearized-network loss `prox`.
- The Hessian and Gauss-Newton spectra of the 150M model, estimated with Lanczos quadrature at probe depth 1200, split into a head of about the vocabulary size and a power-law tail; the tail is the same across batch sizes and is not changed by the Adam preconditioner.
- Training is tested for local stability by running preconditioned SGD on the quadratic expansion over a grid of learning-rate and batch-size multipliers. At batch sizes 1 and 64 the stability boundary follows the learning-rate to batch-size ratio, at batch size 1024 it has a flat cutoff, and training occurs within a factor of two of the boundary in all cases.
- The paper distinguishes mean-square stability, in which the expected squared displacement stays bounded, from Lyapunov stability, in which the log-norm stays bounded, and reports settings that are stable under the second but not the first.

## Limits

- The experiments use one model scale, one architecture, one optimizer and one dataset; the paper says that other model sizes and optimizers are left to future work.
- The quadratic approximation is much less accurate at early times, and the constant-learning-rate run with an exponential moving average is tracked poorly; the paper leaves the cause open.
- The Hessian of the true loss has negative eigenvalues, which the Gauss-Newton surrogate does not have; the paper leaves a detailed study of the dropped term to future work.
- The paper is an arXiv preprint and has not been peer reviewed.
