---
type: paper
title: "Adan: Adaptive Nesterov Momentum Algorithm for Faster Optimizing Deep Models"
authors: [Xingyu Xie, Pan Zhou, Huan Li, Zhouchen Lin, Shuicheng Yan]
year: 2024
venue: "IEEE Transactions on Pattern Analysis and Machine Intelligence 46(12):9508-9520"
arxiv: "2208.06677"
doi: 10.1109/TPAMI.2024.3423382
summary: Introduces Adan, an adaptive optimizer whose momentum estimate averages the Nesterov-adjusted gradient, and proves a stochastic gradient complexity that matches the lower bound.
review: draft
---

## What it shows

- Introduces [[Adan]], an adaptive gradient algorithm that averages a Nesterov-adjusted gradient — the gradient plus a fraction of its difference from the previous step — in place of the gradient in the first- and second-order moment estimates, and that applies weight decay outside the loss by proximation (Section III-B, Algorithm 1).
- Proves that Adan reaches an $\varepsilon$-approximate first-order stationary point with stochastic gradient complexity $O(c_\infty^{2.5}\varepsilon^{-4})$ under smoothness and an unbiased, bounded gradient oracle, and $O(c_\infty^{1.25}\varepsilon^{-3.5})$ with a Lipschitz Hessian and a restart condition, matching the lower bounds the paper cites (Theorems 1 and 2).
- Reports experiments on vision, language, graph and reinforcement-learning tasks in which Adan surpasses the compared optimizers at the settings tried (Section V).

## Limits

- The convergence results are for the stochastic nonconvex problem of Section III, Theorem 1 under Assumptions 1 and 2 and Theorem 2 under Assumptions 1–3; they bound the gradient norm of the training objective, not the generalization error or the test performance of a trained network.
- The experiments tune the step size, the warm-up epochs and the weight decay of Adan while fixing the other hyperparameters (Appendix B-D), so the comparisons depend on that tuning.

> [!notation]
> - $\varepsilon$ — the accuracy of the stationary point: the bound on the squared gradient norm that the theorems aim at.
> - $c_\infty$ — the bound on the largest entry of the stochastic gradient.
