---
type: definition
kind: object
family: activation
formula: "\\begin{cases} x & \\text{if } x > 0, \\\\ \\alpha(\\mathrm{e}^{x} - 1) & \\text{if } x \\le 0 \\end{cases}"
smooth: no
monotone: yes
bounded: no
positively-homogeneous: no
polynomial: no
gated: no
summary: "The exponential linear unit, the activation that is the identity for positive inputs and an exponential that saturates to a negative value for negative inputs."
axis: architecture
source: "[[clevert2016fast]]"
locator: "Section 3, Equation (15)"
review: draft
---

**The exponential linear unit** (ELU) is the activation

$$\varphi(x) = \begin{cases} x & \text{if } x > 0, \\ \alpha\,(\mathrm{e}^{x} - 1) & \text{if } x \le 0, \end{cases}$$

with a positive hyperparameter $\alpha$ that fixes the value $-\alpha$ at which the negative branch saturates. Its derivative is

$$\varphi'(x) = \begin{cases} 1 & \text{if } x > 0, \\ \varphi(x) + \alpha & \text{if } x \le 0. \end{cases}$$

The positive branch is the identity, as in the rectified linear unit, so its derivative is one and does not vanish. The negative branch takes values between $-\alpha$ and zero and is increasing, so the activation takes negative values, which the source says pushes the mean of the activations closer to zero, and it saturates for negative arguments, which the source says makes the deactivation state non-informative. The source uses $\alpha = 1.0$ in its experiments.

```quote
The exponential linear unit (ELU) with $0<\alpha$ is

$\displaystyle f(x)\ =\ \begin{cases}x&\mbox{if }x>0\\
\alpha\ (\exp(x)-1)&\mbox{if }x\leq 0\end{cases}\quad,\quad f^{\prime}(x)\ =\ \begin{cases}1&\mbox{if }x>0\\
f(x)+\alpha&\mbox{if }x\leq 0\end{cases}\ .$

(15)
```

> [!notation]
> - $\alpha$ — the hyperparameter of the exponential linear unit: the value $-\alpha$ at which its negative branch saturates.

## Remarks

- The activation is continuous for every $\alpha>0$, and its derivative is continuous at zero when $\alpha=1$. Its second derivative is then $1$ from the left of zero and $0$ from the right, so the activation is not infinitely differentiable there; for $\alpha\ne1$ it is not differentiable at zero at all. It is therefore not smooth in the sense of that property, although it is smooth on each side of zero.
- The derivative in Equation (15) is positive everywhere for $\alpha>0$, so the function is strictly increasing; it is the identity and unbounded above for positive arguments, and it is bounded below by $-\alpha$, so its values do not lie in a bounded interval.
- It is not positively homogeneous: multiplying a negative input by a positive number does not multiply the output by the same number in general, since the negative branch is exponential and not linear. It is not a polynomial, since the negative branch is exponential, and it is not gated, since it does not multiply two projections of its input.
