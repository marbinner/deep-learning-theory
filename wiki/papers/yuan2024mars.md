---
type: paper
title: "MARS: Unleashing the Power of Variance Reduction for Training Large Models"
authors: [Huizhuo Yuan, Yifeng Liu, Shuang Wu, Xun Zhou, Quanquan Gu]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025), PMLR 267:73553-73587"
arxiv: "2411.10438"
summary: "A unified framework that adds variance reduction, through a scaled stochastic recursive momentum, to preconditioned gradient methods, with instances built on AdamW, Lion and Shampoo."
review: draft
---

> [!notation]
> - $T$ — the number of training steps.
> - $\beta$ — one of the two decay rates of the momentum and of the squared gradient, as in Theorem B.6.
> - $\gamma_t$ — the strength of the variance-reduction correction, as in Section 3.1.
> - $\xi_{t-1}$ — the data batch of the previous step, as in Remark 3.3.

## What it shows

- Proposes MARS (Make vAriance Reduction Shine), a unified optimization framework that reconciles preconditioned gradient methods with variance reduction via a scaled stochastic recursive momentum technique, and gives three instances based on AdamW, Lion and Shampoo (Abstract).
- The scaling parameter controls the strength of the variance-reduction correction; at $\gamma_t = 1$ the momentum is the STORM momentum and at $\gamma_t = 0$ the algorithm reduces to AdamW (Section 3.1).
- Under standard assumptions MARS achieves a convergence rate that the paper summarises as $O(T^{-1/3})$, which it compares with the $O(T^{-1/4})$ rate it states is attainable by AdamW without a theorem or a citation for it; the bound its Theorem B.6 states is $O(\log(T)/T^{1/3})$ (Section 3.1, Theorem B.6).
- On the GPT-2 large model trained on OpenWebText, AdamW needs 50 billion tokens to reach a validation loss of 2.58, where MARS needs 28 billion, and reaches a final validation loss of 2.51 (Section 1). The experiments report the best validation losses of the GPT-2 large runs as 2.511 for MARS-AdamW and 2.568 for AdamW (Section 4.2).

## Limits

- The convergence rate is proved for the variance-reduced AdamW of Algorithm 2 under Assumptions B.1 (bounded variance), B.2 ($L$-smoothness) and B.3 (the preconditioner bounded below), together with a bound on the parameters and the step sizes and $\beta$ schedules of Theorem B.6; the GPT-2 experiments of Section 4 are on OpenWebText, and the paper also reports runs on FineWeb-Edu 100B (Appendix E.3) and on CIFAR-10 and CIFAR-100 with ResNet-18 (Appendix E.4).
- In practice the method is often run in an approximate form (MARS-approx) that takes the older gradient of the difference at the previous step's own batch $\xi_{t-1}$ rather than at the current batch, and differs from the update that the convergence analysis covers (Remark 3.3).
