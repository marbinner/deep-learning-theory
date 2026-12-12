---
type: paper
title: "Lookahead Optimizer: k steps forward, 1 step back"
authors: [Michael R. Zhang, James Lucas, Geoffrey Hinton, Jimmy Ba]
year: 2019
venue: Advances in Neural Information Processing Systems 32 (NeurIPS 2019)
arxiv: "1907.08610"
summary: Introduces Lookahead, an outer-loop optimizer that keeps slow weights which move towards the fast weights of any inner optimizer every k steps.
review: draft
---

## What it shows

- Introduces [[Lookahead optimizer]], which updates a set of fast weights $k$ times with any inner optimizer and then moves a set of slow weights towards them by linear interpolation (Algorithm 1 and Section 2).
- Shows that the slow-weight trajectory is an exponential moving average of the fast weights at the end of each inner loop, whatever the inner optimizer (Section 2, Equations (1) and (2)).
- Shows on a noisy quadratic model that Lookahead with stochastic gradient descent as its inner optimizer, at a learning rate $0 < \eta < 2/\lambda_{\max}(H)$ where $H$ is the Hessian of the quadratic, has a steady-state variance strictly smaller than that of stochastic gradient descent alone at the same learning rate, for a slow-weights step size in $(0, 1)$ (Proposition 2 and its Remarks, Section 3.1).
- Shows in the deterministic quadratic model that Lookahead improves the convergence rate of classical momentum in the under-damped regime, and is slightly worse in the over-damped regime (Section 3.2 and Figure 4).
- Reports faster convergence and competitive or better validation performance for Lookahead around stochastic gradient descent on CIFAR-10/100 and ImageNet, around stochastic gradient descent or Adam on Penn Treebank, and around Adam on WMT 2014 English-to-German (Section 5); the CIFAR baseline that the paper calls Adam is AdamW (Appendix C.1).

## Limits

- The convergence analysis is for quadratic objectives, noisy and deterministic, and not for the loss of a neural network.
