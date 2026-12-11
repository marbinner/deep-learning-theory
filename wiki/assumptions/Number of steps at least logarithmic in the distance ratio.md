---
type: assumption
summary: The number of steps is at least twice one plus the base-two logarithm of the ratio of the last bound to the initial bound.
axis: regime
source: "[[mishchenko2023prodigy]]"
locator: "Lemma 1"
review: draft
---

The number of steps $T$ is at least

$$T \ge 2\log_{2+}\!\left( \frac{\delta_T}{\delta_0} \right) , \qquad \log_{2+}(x) = 1 + \log_2 x ,$$

where $\delta_T$ is the last bound that the method holds and $\delta_0$ the initial one. This is the condition of Lemma 1, under which the smallest ratio $\delta_{t+1} \big/ \sqrt{\sum_{i=0}^{t} \delta_i^2}$ over the steps is bounded by a term with the square root of a logarithm.

```quote
Let $d_{0}\leq d_{1}\leq\dotsb\leq d_{N}$ be positive
numbers and assume $N\geq 2\log_{2+}(\frac{d_{N}}{d_{0}})$, where $\log_{2+}(\cdot)=1+\log_{2}(\cdot)$. Then,
```

> [!notation]
> - $T$ — the number of steps taken so far.
> - $\delta_t$ — the lower bound on the distance to the solution that the method holds at step $t$; $\delta_0$ is its initial value.
> - $D$ — the distance from the initial parameters to a minimizer.

## Remarks

- The source writes the condition in terms of the last bound of the sequence. Since the theorems that use the lemma have $\delta_T \le D$, where $D$ is the [[Distance to the solution|distance to the solution]], the condition $T \ge 2\log_{2+}(D/\delta_0)$ is sufficient for it, and it is the form in which the rate is stated.
- The non-asymptotic theorem of [[defazio2023dadaptation]] states the analogous condition as $n \ge 2\log_2(D/d_0)$ (Theorem 2), without the plus one.
- The source's Theorem 2 does not repeat the condition in its statement; its proof applies Lemma 1, which requires it (Appendix A.4).
