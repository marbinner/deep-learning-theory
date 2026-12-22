---
type: paper
title: "Sliding down the stairs: how correlated latent variables accelerate learning with neural networks"
authors: [Lorenzo Bardone, Sebastian Goldt]
year: 2024
venue: "ICML"
arxiv: "2404.08602"
summary: "Proves for a single neuron trained by online SGD how many samples it needs to find a direction visible in the covariance and one visible in higher cumulants, and that correlated latent variables remove most of the difference."
review: draft
---

## What it shows

- The task is to tell isotropic Gaussian inputs from inputs of the mixed cumulant model, which have one direction of larger variance and one non-Gaussian direction of unit variance. The learner is one neuron on the sphere, trained by online SGD on the correlation loss from a uniform start (Sections 2.1 and 2.4).
- With independent latent variables the non-Gaussian direction is not found within a number of steps that is small against both $d^3$ and $1/(\eta^2 d)$, where $\eta$ is the learning rate and $\eta d \to 0$ (Proposition 3).
- The direction of larger variance is found from about $d \log^2 d$ samples at the best learning rate. If the latent variables are positively correlated and the start has matching signs, the non-Gaussian direction is found from the same number (Proposition 4).
- Correlated latent variables also put the non-Gaussian direction into the covariance of the inputs, through a cross term with the other direction (Section 4.2, Eq. 15).

The paper multiplies the gradient by `δ/d` and states its conditions for `δ`. The learning rate $\eta$ of this note is the whole factor `δ/d`, so the paper's `δ` is $\eta d$.

## Limits

- The theorems are about one neuron, a new example at each step, and the search phase only: they say when a correlation of constant size is reached, not what happens afterwards (Section 3.2).
- The impossibility holds up to about $1/(\eta^2 d)$ steps. After that the noise of the steps dominates and the analysis says nothing (Section 3.2).
- The loss is the correlation loss of a classification task. [[bardone2026theory]] carries the two propositions over to denoising score matching.
