---
type: paper
title: "Adam Can Converge Without Any Modification On Update Rules"
authors: ["Yushun Zhang", "Congliang Chen", "Naichen Shi", "Ruoyu Sun", "Zhi-Quan Luo"]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2208.09632"
summary: Proves that vanilla Adam converges when its second-moment decay rate is large, and diverges on some problems when it is small.
review: draft
---

## What it shows

> [!notation]
> - $\beta_1$, $\beta_2$ — the exponential decay rates of the first and second moment estimates of [[Adam]]; the sources write them `${\beta}_{1}$` and `${\beta}_{2}$`.
> - $T$ — the number of steps of the optimization.
> - $D_0$, $D_1$ — the constants of the growth condition on the per-term gradients: $D_1$ scales the gradient norm of the whole sum and $D_0$ is the part that stays when the whole gradient vanishes.

- **The order of picking the problem and the hyperparameters** (Section 1, Section 4): the divergence examples of [[reddi2018convergence]] change the number of terms of the finite-sum objective with the hyperparameters, while practice fixes the objective first and then tunes the decay rates; the paper points out that the default settings of deep learning libraries, $(0.9, 0.999)$ for the two decay rates, live in the region the examples call divergent.
- **Convergence of vanilla Adam** (Theorem 3.1, Corollary 3.2, Section 3.1): on a finite-sum objective with an $L$-Lipschitz gradient that is bounded below, whose per-term gradients obey a growth condition $\sum_i \lVert \nabla f_i(x) \rVert^2 \le D_1 \lVert \nabla f(x) \rVert^2 + D_0$, with randomly shuffled iterations and a step size that decays like the inverse square root of the step count, Adam with $\beta_1 < \sqrt{\beta_2} < 1$ and $\beta_2$ above a threshold that depends on the sample size reaches, in expectation, the minimum of the gradient norm and of a scaled gradient norm over a window of iterations, at a rate $O(\log T / \sqrt{T})$ plus a term $O(\sqrt{D_0})$ that is the size of the neighbourhood it converges to; under the strong growth condition $D_0 = 0$ it converges to critical points. The analysis does not assume bounded gradients, and as $\beta_2$ grows it covers any $\beta_1 \in [0, 1)$, including the default $0.9$.
- **Divergence for small second-moment decay** (Proposition 3.3, Section 3.2): for any fixed function class there is an objective in it on which Adam's iterates and function values diverge to infinity when the two decay rates satisfy analytic conditions; the region of divergent decay rates grows with the sample size and, with the number of terms allowed to grow, recovers the divergence of [[reddi2018convergence]] for every pair of decay rates (Corollary 4.1).

## Limits

- The convergence result is for randomly shuffled iterations of a finite sum with a step size that decays with the epoch, $\eta_1/\sqrt{nk}$, and for a threshold on $\beta_2$ that is sufficient but not sharp: the paper measures the practical threshold on MNIST and CIFAR-10 and finds it much weaker than its bound.
- The guarantee is on the gradient norm at iterates of the outer loop, up to a neighbourhood whose size is set by $D_0$; it says nothing about which minimum a non-convex objective reaches or about generalization.
- The experiments of the paper that show the phase diagram of behaviour are on a convex function and on MNIST and CIFAR-10 classification; the phase diagram itself is computed from the analytic conditions.
