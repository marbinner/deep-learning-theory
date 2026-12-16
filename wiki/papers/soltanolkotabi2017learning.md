---
type: paper
title: "Learning ReLUs via Gradient Descent"
authors: ["Mahdi Soltanolkotabi"]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1705.04591"
summary: Proves that projected gradient descent from zero recovers the weight vector of a noiseless ReLU neuron from Gaussian inputs with a sample size set by the Gaussian width of the descent cone.
review: draft
---

## What it shows

> [!notation]
> - $\mathcal{R}$ — the regularizing function that describes the constraint set.
> - $n_0$ — the minimal sample size: the squared Gaussian width of the descent cone.
> - $\omega$ — the Gaussian width of a set.
> - $c$ — the numerical constant in the sample-size threshold.
> - $\gamma$ — the constant in the probability bound.
> - $\varepsilon$ — the target error of the estimated weight vector.

- Studies learning a bias-free ReLU neuron $x \mapsto \max(0, \langle w, x \rangle)$ in the high-dimensional regime where the number of observations is smaller than $d$, assuming the weight belongs to a closed set, convex or nonconvex, described by a proper regularizer $\mathcal{R}$ (Section 1 and Section 3).
- For inputs i.i.d. $\mathcal{N}(0, I_d)$ and labels $y_i = \max(0, \langle x_i, w^\star \rangle)$, projected gradient descent from $w_0 = 0$, with step size one and projection onto the set where $\mathcal{R}(w) \le \mathcal{R}(w^\star)$, obeys $\lVert w_t - w^\star \rVert \le 2^{-t} \lVert w^\star \rVert$ with probability at least $1 - 9\exp(-\gamma n)$ once $n > c n_0$, where $n_0$ is the squared Gaussian width of the descent cone of $\mathcal{R}$ at $w^\star$ intersected with the unit ball and $c$ is a numerical constant (Theorem 3.1).
- The convergence is linear in the number of projected gradient steps, so reaching an error $\varepsilon$ takes $O(\log(1/\varepsilon))$ iterations and total time $O(n d \log(1/\varepsilon))$ (Section 3).

## Limits

- The setting is realizable and noiseless, with exact Gaussian inputs and a bias-free ReLU target; the weight vector belongs to the constraint set of a possibly nonconvex regularizer.
- The sample threshold is stated through the Gaussian width $n_0$, not in elementary terms for each regularizer, and the theorem says nothing about agnostic labels, other activations, nonzero bias, or noise.
- The algorithm is projected gradient descent with step size one from zero, not gradient descent with a free step size or a random initialization.
