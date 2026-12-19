---
type: paper
title: "A Theory of Non-Linear Feature Learning with One Gradient Step in Two-Layer Neural Networks"
authors: [Behrad Moniri, Donghwan Lee, Hamed Hassani, Edgar Dobriban]
year: 2023
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML), PMLR 235:36106-36159, 2024"
arxiv: "2310.07891"
summary: Shows that one gradient step on the first layer of a two-layer network with a step size growing as a power of the sample size adds one spike per polynomial degree to the feature matrix, and characterizes the error it removes.
review: draft
---

## What it shows

Let $n$ be the sample size, $d$ the input dimension and $N$ the width of the network, and let $\alpha$ be the exponent of the step size, $\eta \asymp n^\alpha$.

- Studies a two-layer network on standard Gaussian inputs with a single-index teacher, trained in two steps: one gradient step of size $\eta \asymp n^\alpha$ on the first layer from a uniform-on-the-sphere initialization, then ridge regression on the output layer on a disjoint half of the samples (Section 2.1).

> [!notation]
> - $N$ — the width of the network.
> - $\alpha$ — the exponent of the step size: $\eta \asymp n^\alpha$.

- Proves that for $\alpha$ in the interval $((s-1)/(2s),\ s/(2s+2))$ the updated feature matrix equals the untrained feature matrix plus $s$ rank-one spikes, each a degree-$k$ polynomial feature of the estimated target direction against the $k$-th Hermite coefficient of the activation, with operator-norm error $o(\sqrt{n})$ (Theorem 3.1), and that the top-$s$ left singular subspace of the feature matrix converges to the span of those polynomial features (Theorem 3.2). The paper writes $s$ as $\ell$; the wiki keeps $\ell$ for the loss.

> [!notation]
> - $s$ — the number of spikes the step size produces, an integer that grows with the step size.

- Proves equivalence theorems that replace the trained features by this spike approximation in the training loss and the test error without changing their limits (Theorems 4.1 and 4.2), and then exact limits: the training-loss improvement over the untrained model is a non-negative quantity $\Delta_s$ that grows with the strength of the $s$-th Hermite component of the teacher (Theorem 4.3, Corollary 4.4), and likewise for the test error (Theorem 4.5).

> [!notation]
> - $\Delta_s$ — the limiting improvement of the training loss of the one-step model over the untrained model.

- Shows the consequence: with a constant step size only the linear component of the teacher is learned, and a step size in the $s = 2$ window fits the quadratic component as well; if the teacher has no linear Hermite component the one-step update changes nothing asymptotically.
- Verifies the theory by simulation on shifted ReLU: two spikes appear at $\eta = n^{0.29}$ and the errors in the two settings with and without a quadratic component of the teacher diverge exactly in the $s = 2$ window (Section 5).

## Limits

- The analysis is in the proportional asymptotic regime, with the sample size, the dimension and the width all growing at fixed ratios, and needs sample splitting: the gradient step and the ridge regression use disjoint halves of the data, which the authors say does not cover the case where both use the same data (Section 6).
- The step-size windows leave the boundary case $\alpha = (s-1)/(2s)$ and the case $\alpha = 1/2$, where the number of spikes diverges, open; the paper names both as future work.
- The teacher is a single-index model with a Hermite expansion satisfying a decay condition; the network is two layers and only the first layer is trained by the gradient step.
