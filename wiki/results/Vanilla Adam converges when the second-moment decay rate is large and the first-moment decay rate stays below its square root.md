---
type: result
summary: Vanilla Adam reaches a neighbourhood of the critical points at a rate that decays like the logarithm of the number of steps over its square root, when the second-moment decay rate is large enough.
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2022adamconverge]]"
locator: "Theorem 3.1"
about: ["[[Adaptive gradient methods]]"]
uses: ["[[Adam]]"]
assumes: ["[[Adam]]", "[[Finite-sum objective with a growth condition on the per-term gradients]]"]
independent-of: [data, target, architecture, initialization]
shows: ["[[Implicit bias]]"]
review: draft
---

[[zhang2022adamconverge]] prove that vanilla [[Adam]], with no modification of its update rules, converges when the objective is fixed before the hyperparameters, as in practice. The objective is a finite sum $f = \frac{1}{n}\sum_i f_i$ of terms with an $L$-Lipschitz gradient that is bounded below by $f_{\min}$, and the per-term gradients obey the growth condition

$$\sum_{i=0}^{n-1} \lVert \nabla f_i(x) \rVert^2 \le D_1 \lVert \nabla f(x) \rVert^2 + D_0 \qquad \text{for all } x,$$

which contains the constant-variance condition at $D_1 = 1/n$ and, at $D_0 = 0$, the strong growth condition under which every per-term gradient vanishes when the whole gradient does. With randomly shuffled iterations, step size $\eta_k = \eta_1/\sqrt{nk}$ decaying like the inverse square root of the product of the sample size and the step index, decay rates $\beta_1 < \sqrt{\beta_2} < 1$ and $\beta_2$ above a threshold that depends on the sample size, Adam reaches, in expectation,

$$\min_{r \in [r_m, T]} \mathbb{E}\Bigl[ \min\bigl( \sqrt{2 D_1 d / D_0}\, \lVert \nabla f(x_r) \rVert^2,\ \lVert \nabla f(x_r) \rVert \bigr) \Bigr] = O\Bigl(\frac{\log T}{\sqrt{T}}\Bigr) + O(\sqrt{D_0}),$$

so it converges to a neighbourhood of the critical points whose size is set by $D_0$; under the strong growth condition $D_0 = 0$ it converges to critical points. As $\beta_2$ grows, the result covers any $\beta_1 \in [0, 1)$, including the default $0.9$. The analysis does not assume bounded gradients, unlike the bounds of [[defossez2020simple]].

```quote
For any $f(x)\in\mathcal{F}_{L,D_{0},D_{1}}^{n,f^{*}}(\mathbb{R}^{d})$, we assume the hyperparameters in Algorithm 1 satisfy: $\beta_{1}<\sqrt{\beta_{2}}<1$; $\beta_{2}$ is greater or equal to a threshold $\gamma_{1}(n)$; and $\eta_{k}=\frac{\eta_{1}}{\sqrt{nk}}$. [...] we have the following results for any $T>k_{m}$: [...] $\displaystyle\min_{k\in[k_{m},T]}\mathbb{E}\left\{\min\left[\sqrt{\frac{2D_{1}d}{D_{0}}}\|\nabla f(x_{k,0})\|_{2}^{2},\|\nabla f(x_{k,0})\|_{2}\right]\right\}=\mathcal{O}\left(\frac{\log T}{\sqrt{T}}\right)+\mathcal{O}(\sqrt{D_{0}}).$
```

> [!notation]
> - $T$ — the number of optimization steps.
> - $f_{\min}$ — the smallest value of the objective; the source writes it `$f^{*}$`.
> - $r_m$ — the first step of the window over which the minimum is taken; the source writes it `$k_{m}$`.

## Proof

The source proves the theorem in its Section 3.1 and Section 5, with techniques that handle the momentum of Adam under any large $\beta_1$ regardless of the gradient magnitude; the paper notes that the divergence of [[reddi2018convergence]] does not contradict it, because those counterexamples change the number of terms of the finite sum with the hyperparameters, while this theorem fixes the function class first.

## Remarks

- The guarantee is on the gradient norm at iterates of the outer loop, up to a neighbourhood whose size is set by $D_0$, and on a finite sum with a step size that decays with the product of the sample size and the step index; it says nothing about which minimum a non-convex objective reaches or about generalization.
- The threshold on $\beta_2$ is sufficient but not sharp: the paper measures the practical threshold on MNIST and CIFAR-10 and finds it much weaker than its bound.
- The paper also proves divergence (Proposition 3.3): for any fixed function class there is an objective in it on which Adam's iterates and function values diverge when the decay rates satisfy analytic conditions; the region of divergent decay rates grows with the sample size and, with the number of terms allowed to grow, recovers the divergence of [[reddi2018convergence]] for every pair of decay rates.
- The source writes the objective `f`, its smallest value `f^{*}`, the growth constants `D_{0}`, `D_{1}`, the step index `k` and the step size `\eta_{k}`; this wiki writes the objective as in [[Notation for losses and risks]], declares the growth constants and the step index in [[Finite-sum objective with a growth condition on the per-term gradients]] and here, and writes the step size as in [[Stochastic gradient descent (definition)]].