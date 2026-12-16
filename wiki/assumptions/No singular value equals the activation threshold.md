---
type: assumption
summary: The rescaled time threshold (2s)^{-1} is not equal to any singular value of the input-output correlation matrix.
axis: target
source: "[[martin2026silent]]"
locator: "Theorem 11"
uses: ["[[Input-output correlation matrix]]"]
review: draft
---

Let $C$ be the [[input-output correlation matrix]], with singular values $s_1 \ge \cdots \ge s_r > 0$, and let $s > 0$ be the rescaled time variable, with threshold $\tau_s = (2s)^{-1}$. The condition is that no singular value of $C$ equals $\tau_s$,

$$s_i \neq \tau_s \qquad \text{for every } i = 1, \dots, r.$$

This avoids a tie at the threshold at which the prediction switches modes on.

```quote
Let $s>0$, set $x_{s}=(2s)^{-1}$, and assume that no singular value of $\mathbf{C}$ equals $x_{s}$ and that $\#\{i:\sigma_{i}>x_{s}\}\leq m$.
```

> [!notation]
> - $\tau_s$ — the threshold $(2s)^{-1}$ at rescaled time $s$; the source writes it `x_s`.

## Remarks

- The source states this condition in Theorem 11 together with the width condition $\#\{i:\sigma_i > \tau_s\} \le m$; this note keeps only the condition on the target, and the width condition is stated in the result.
- The condition is on the singular values of $C$ relative to the rescaled time variable $s$, so it is a target condition for each fixed $s$.
