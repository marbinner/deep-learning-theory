---
type: paper
title: "Neural Networks can Learn Representations with Gradient Descent"
authors: [Alex Damian, Jason D. Lee, Mahdi Soltanolkotabi]
year: 2022
venue: "Conference on Learning Theory (COLT) 2022"
arxiv: "2206.15144"
summary: Proves that gradient descent on a two-layer ReLU network learns the hidden subspace of a low-degree polynomial target and needs far fewer samples than any rotationally invariant kernel method.
review: draft
---

## What it shows

Let $f^\star$ be a degree-$p$ polynomial of a standard Gaussian input $x$ that depends on $r$ relevant directions, and let $\kappa$ be the normalized condition number of its expected Hessian.

- Under a non-degeneracy condition on that Hessian, a two-step procedure — one large gradient step on the first layer of a symmetrically initialized two-layer ReLU network of width $m$, then gradient descent on the output layer with weight decay, on $n$ training samples — reaches excess $L^1$ loss $\tilde{O}(\sqrt{d r^p \kappa^{2p}/n} + \sqrt{r^p \kappa^{2p}/m} + n^{-1/4})$ with probability at least $0.99$, for $n \ge \tilde\Omega(d^2 \kappa^2 r)$ (Theorem 1).

> [!notation]
> - $r$ — the number of relevant directions of the target.
> - $\kappa$ — the normalized condition number of the expected Hessian of the target.

- Shows the network learns features that span the principal subspace of the target: the first step aligns the first-layer weights with the quadratic component of the target, and the output layer then fits a one-dimensional model on that direction (Section 5.1).
- Gives a transfer-learning corollary: after pretraining on one target, retraining only the output layer on a second dataset learns any other polynomial target on the same subspace with width and second-dataset size $\gtrsim r^p$, independent of the ambient dimension, on top of the $d^2 r$ pretraining samples (Theorem 3).
- Proves the non-degeneracy assumption is necessary: without it there is a class of single-index degree-$p$ polynomials that any correlational statistical query learner — and heuristically any polynomial-size gradient-trained network — cannot learn below $n \gtrsim d^{p/2}$ samples (Theorem 2).
- Verifies the predictions by simulation: on a target built from Hermite polynomials of degrees 2 and 4, the trained network reaches vanishing excess risk where random features and the neural tangent kernel stall at the best quadratic predictor (Section 6).

## Limits

- The analysis is for a two-layer ReLU network and a two-step procedure: the first step trains only the first layer with one step of gradient descent, and the second trains only the output layer. The paper names the joint training of both layers as future work (Section 7).
- The bounds hide polylogarithmic factors and treat the degree, the noise level and constants as bounded; the sample complexity is stated up to $\tilde O$.
- The lower bound of Theorem 2 is a statistical-query argument with a heuristic translation to gradient descent, which the authors say is only a heuristic because concentration errors are random rather than adversarial.
- The inputs are standard Gaussian and the target is a polynomial of few relevant directions; nothing is proved for real data.
