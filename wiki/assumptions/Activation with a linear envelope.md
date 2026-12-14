---
type: assumption
summary: The activation is bounded in absolute value by a constant plus a constant times the absolute value of its argument.
axis: architecture
source: "[[matthews2018gaussian]]"
locator: "Definition 1"
review: draft
---

There are constants $c, c' \ge 0$ such that

$$\lvert \varphi(u) \rvert \le c + c' \lvert u \rvert \qquad \text{for every } u \in \mathbb{R}.$$

```quote
A nonlinearity $\phi:\mathbb{R}\mapsto\mathbb{R}$ is said to obey the the linear envelope property if there exist $c,m\geq 0$ such that the following inequality holds

$\displaystyle|\phi(u)|\leq c+m|u|\hskip 6.0pt\forall u\in\mathbb{R}\,.$
```

> [!notation]
> - $u$ — the argument of the activation.
> - $c, c'$ — non-negative constants in the linear bound on the activation.

## Remarks

[[matthews2018gaussian]] call this the linear envelope property and note that the majority of commonly used nonlinearities have it, the sigmoid, ReLU, ELU and SeLU among them, while an exponential nonlinearity would not. The source says that the linear bound on the nonlinearity is what stops it from inducing heavy tail behaviour when a random variable is passed through it, and that the assumption rules out all nonlinearities for which its theory does not hold; it does not name the central limit theorem here.

The source writes the second constant as `m`; this wiki uses $m$ for the width, so it is $c'$ here.