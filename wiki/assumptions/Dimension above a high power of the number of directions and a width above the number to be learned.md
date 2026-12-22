---
type: assumption
summary: "The input dimension exceeds a high power of the number of target directions and of the width, and the width exceeds the number of directions to be learned by a logarithmic factor."
axis: regime
source: "[[ren2025emergence]]"
locator: "Theorem 2.1, Section 2.2; Section 1"
review: draft
---

The target has $P$ directions with weights $a_1^\star \ge \dots \ge a_P^\star$. A network of width $m$ is to learn $P_1 \le P$ directions, with a probability of at least $1 - \delta$. Let $a_{\min} = a_{P_1}^\star$ be the $P_1$-th largest weight, and let $\Delta$ be of the order of $\delta / (m P \max(m, P))$. Then, up to constants,

$$d \gtrsim \Bigl(\sum_{k=1}^{P} a_k^\star\Bigr)^{4} \Delta^{-8}\, a_{\min}^{-4} (\log d)^{4\kappa}, \qquad m \gtrsim P_1 \log\frac{P_1}{\delta} + \log\frac{P}{\delta}, \qquad \frac{m}{(\log m)^3} \gtrsim \Bigl(\log\frac{P_1}{\delta}\Bigr)^2,$$

where $\kappa$ is the [[Information exponent (definition)|information exponent]] of the target.

```quote
Assume the teacher model has $P\lesssim d^{c}$ orthogonal neurons for some small but fixed $c>0$, and the activation $\sigma$ is an even function with information exponent $k_{*}>2$.
```

> [!notation]
> - $P$ — the number of directions of the target. Here $P$ counts directions, not parameters.
> - $P_1$ — the number of directions that are to be learned.
> - $a_k^\star$ — the weight of the $k$-th direction in the target.
> - $a_{\min}$ — the $P_1$-th largest weight of the target.
> - $c$ — a small positive constant.
> - $\delta$ — the probability with which the statement may fail.
> - $\Delta$ — a small number that sets how sharp the learning times are.

## Remarks

- Since $1/\Delta$ is at least of the order of $m P^2$, the first condition makes $d$ at least of the order of $m^8 P^{16}$. The number of directions may grow with the dimension, but only as a small power of it. The source states the range as `P \lesssim d^c` for a small fixed $c > 0$ (Section 1).
- The width needs to exceed the number of directions to be learned by a logarithm only.
- The source writes $P_1$ as `P_*` and $a_{\min}$ as `a_{\min_*}`.
